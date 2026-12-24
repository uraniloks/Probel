//! Build a deterministic acyclic dictionary from the decompressed wordfreq rows.
//! Usage: rustc -O index.rs && index words.txt words.idx
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{BufWriter, Write};

struct Row<'a> {
    word: &'a str,
    frequency: u8,
    order: usize,
}

// Each state occupies one header followed by its arcs. The header stores
// frequency (zero = nonterminal), total arc count, and frequent arc count.
// Each arc stores a letter in its high byte and a word offset in its low 24 bits.
struct Index {
    words: Vec<u32>,
    states: HashMap<Vec<u32>, u32>,
}

impl Index {
    fn build(&mut self, rows: &[Row], depth: usize) -> (u32, usize) {
        let terminal = rows[0].word.len() == depth;
        let mut i = usize::from(terminal);
        let mut frequency = 0;
        let mut earliest = usize::MAX;
        if terminal {
            frequency = rows[0].frequency;
            if frequency <= 63 {
                earliest = rows[0].order;
            }
        }
        let mut arcs = vec![];
        while i < rows.len() {
            let c = rows[i].word[depth..].chars().next().unwrap();
            let start = i;
            i += 1;
            while i < rows.len() && rows[i].word[depth..].starts_with(c) {
                i += 1;
            }
            let (child, first) = self.build(&rows[start..i], depth + c.len_utf8());
            earliest = earliest.min(first);
            let code = match c {
                'a'..='z' => c as u32,
                'а'..='я' | 'ё' => c as u32 - 0x400,
                _ => panic!("unexpected letter: {}", c),
            };
            assert!(child < 1 << 24);
            arcs.push((first, (code << 24) | child));
        }
        // Preserve the original trie's reverse insertion order for scored
        // candidates. Rare-only branches are used by exact lookup only.
        arcs.sort_by_key(|&(first, edge)| (first == usize::MAX, !first, edge >> 24));
        let common = arcs.iter().take_while(|a| a.0 != usize::MAX).count();
        let mut state = Vec::with_capacity(arcs.len() + 1);
        state.push(frequency as u32 | ((arcs.len() as u32) << 8) | ((common as u32) << 16));
        state.extend(arcs.into_iter().map(|(_, arc)| arc));
        // States with the same suffixes and frequencies share all their storage.
        if let Some(&offset) = self.states.get(&state) {
            return (offset, earliest);
        }
        let offset = self.words.len() as u32;
        self.words.extend(&state);
        self.states.insert(state, offset);
        (offset, earliest)
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<_> = env::args_os().collect();
    assert_eq!(args.len(), 3);
    let input = fs::read_to_string(&args[1])?;
    let mut groups = [Vec::new(), Vec::new()];
    for (order, line) in input.lines().enumerate() {
        let word = &line[1..];
        let frequency = line.as_bytes()[0] - 33;
        assert!(frequency > 0 && (3..=26).contains(&word.chars().count()));
        groups[usize::from(!word.is_ascii())].push(Row {
            word,
            frequency,
            order,
        });
    }
    let mut index = Index {
        words: vec![0, 0, 0],
        states: HashMap::new(),
    };
    for (i, rows) in groups.iter_mut().enumerate() {
        rows.sort_unstable_by_key(|row| row.word);
        assert!(rows.windows(2).all(|pair| pair[0].word != pair[1].word));
        index.words[i + 1] = index.build(rows, 0).0;
    }
    let mut out = BufWriter::new(fs::File::create(&args[2])?);
    println!(
        "{} states, {} bytes",
        index.states.len(),
        index.words.len() * 4
    );
    out.write_all(&((index.words.len() * 4) as u32).to_le_bytes())?;
    for word in index.words {
        out.write_all(&word.to_le_bytes())?;
    }
    out.flush()
}

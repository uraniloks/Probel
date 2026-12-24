//! Evidence for a correction comes from a common phrase, not the spelling
//! of the suspect word. Only the extra unranked vocabulary uses these rules.
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

struct Evidence {
    left: &'static str,
    right: &'static str,
    block: &'static str,
}

static PHRASES: LazyLock<HashMap<&str, Evidence>> = LazyLock::new(|| {
    let mut phrases = HashMap::new();
    for line in include_str!("../context.txt").lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split('|');
        let word = fields.next().unwrap();
        let entry = Evidence {
            left: fields.next().unwrap(),
            right: fields.next().unwrap(),
            block: fields.next().unwrap(),
        };
        assert!(fields.next().is_none() && phrases.insert(word, entry).is_none());
    }
    phrases
});

pub fn can_follow(word: &str) -> bool {
    static NEXT: LazyLock<HashSet<&str>> = LazyLock::new(|| {
        PHRASES
            .values()
            .flat_map(|entry| entry.right.split_ascii_whitespace())
            .collect()
    });
    NEXT.contains(word)
}

fn space(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\t')
}

fn matches_left(patterns: &str, text: &str) -> bool {
    patterns.split_ascii_whitespace().any(|phrase| {
        let mut words = text.rsplit(space).filter(|s| !s.is_empty());
        phrase.rsplit('_').all(|part| words.next() == Some(part))
    })
}

pub fn supports(candidate: &str, before: &str, following: Option<&str>) -> bool {
    let Some(entry) = PHRASES.get(candidate) else {
        return false;
    };
    let left = before.to_lowercase();
    if matches_left(entry.block, &left) {
        return false;
    }
    let supported = matches_left(entry.left, &left);
    match following {
        None => supported,
        // A left match was already offered at the preceding space. Don't
        // immediately reapply it if the user just undid it.
        Some(next) => !supported && entry.right.split_ascii_whitespace().any(|s| s == next),
    }
}

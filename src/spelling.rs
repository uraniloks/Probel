use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

// A read-only PE section. Windows faults in the pages reached by the search.
// No unpacking, heap copy, startup scan, or index cache on disk.
static INDEX: &[u8] = include_bytes!("../words.idx");
fn at(n: usize) -> u32 {
    u32::from_le_bytes(INDEX[4 + n * 4..8 + n * 4].try_into().unwrap())
}
fn root(w: &[char]) -> usize {
    at(if w[0].is_ascii() { 1 } else { 2 }) as usize
}
fn arcs(n: usize, common: bool) -> impl Iterator<Item = (char, usize)> {
    let len = ((at(n) >> if common { 16 } else { 8 }) & 255) as usize;
    (n + 1..n + 1 + len).map(|p| {
        let a = at(p);
        let c = a >> 24;
        (
            char::from_u32(if c < 97 { c + 1024 } else { c }).unwrap(),
            (a & 0xffffff) as usize,
        )
    })
}
fn child(n: usize, c: char, common: bool) -> Option<usize> {
    arcs(n, common).find(|a| a.0 == c).map(|a| a.1)
}
fn rank(w: &[char]) -> u8 {
    if w.is_empty() {
        return 99;
    }
    let mut n = root(w);
    for &c in w {
        if let Some(p) = child(n, c, false) {
            n = p
        } else {
            return 99;
        }
    }
    match at(n) as u8 {
        0 => 99,
        v => v,
    }
}
fn freq(s: &str) -> u8 {
    rank(&s.chars().collect::<Vec<_>>())
}
fn penalty(a: char, b: char) -> i32 {
    let keys = "qwertyuiop   asdfghjkl    zxcvbnm      йцукенгшщзхъ фывапролджэ  ячсмитьбюё";
    let pos = |x| keys.chars().position(|k| k == x).unwrap_or(100);
    if matches!(pos(a).abs_diff(pos(b)), 1 | 12..=14) {
        9
    } else if ["ао", "еиё"].iter().any(|g| g.contains(a) && g.contains(b)) {
        11
    } else {
        16
    }
}
struct Query<'a> {
    w: &'a [char],
    path: [char; 28],
    best: String,
    score: i32,
    second: i32,
    original: u8,
    limit: i32,
}
impl Query<'_> {
    fn consider(&mut self, node: usize, depth: usize, cost: i32, edits: u8) {
        let r = (at(node) & 255) as i32;
        let len = self.w.len();
        if r == 0 || r > 63 || edits == 0 {
            return;
        }
        if edits == 2 && (r > 54 || cost > 22 || depth < 6) {
            return;
        }
        if len <= 3 && (r > 39 || cost > 11) || len == 4 && r > 48 {
            return;
        }
        if self.original == 81 {
            if edits != 1 || r > 52 || cost > 12 || len < 5 {
                return;
            }
        } else if self.original != 99
            && (edits != 1 || cost > 8 || i32::from(self.original) - r < 27)
        {
            return;
        }
        let score = r + cost + if edits == 2 { 10 } else { 0 };
        if score > self.limit {
            return;
        }
        if self.best.chars().eq(self.path[..depth].iter().copied()) {
            self.score = self.score.min(score);
            return;
        }
        if score < self.score {
            self.second = self.score;
            self.score = score;
            self.best = self.path[..depth].iter().collect()
        } else {
            self.second = self.second.min(score)
        }
    }
    fn walk(
        &mut self,
        mut node: usize,
        i: usize,
        left: u8,
        edits: u8,
        cost: i32,
        mut depth: usize,
    ) {
        let w = self.w;
        if left == 0 {
            for &c in &w[i..] {
                let Some(p) = child(node, c, true) else {
                    return;
                };
                node = p;
                self.path[depth] = c;
                depth += 1;
            }
            self.consider(node, depth, cost, edits);
            return;
        }
        if i == w.len() {
            self.consider(node, depth, cost, edits)
        } else {
            if let Some(p) = child(node, w[i], true) {
                self.path[depth] = w[i];
                self.walk(p, i + 1, left, edits, cost, depth + 1)
            }
            if i + 1 < w.len() && w[i] != w[i + 1] {
                if let Some(p) = child(node, w[i + 1], true).and_then(|a| child(a, w[i], true)) {
                    self.path[depth] = w[i + 1];
                    self.path[depth + 1] = w[i];
                    self.walk(p, i + 2, left - 1, edits + 1, cost + 1, depth + 2);
                }
            }
            let dup = i > 0 && w[i - 1] == w[i] || i + 1 < w.len() && w[i + 1] == w[i];
            self.walk(
                node,
                i + 1,
                left - 1,
                edits + 1,
                cost + if dup { 5 } else { 12 },
                depth,
            )
        }
        for (c, p) in arcs(node, true) {
            self.path[depth] = c;
            if i < w.len() && c != w[i] {
                self.walk(
                    p,
                    i + 1,
                    left - 1,
                    edits + 1,
                    cost + penalty(c, w[i]),
                    depth + 1,
                )
            }
            self.walk(
                p,
                i,
                left - 1,
                edits + 1,
                cost + if i > 0 && w[i - 1] == c { 7 } else { 10 },
                depth + 1,
            )
        }
    }
}
fn undouble(w: &[char]) -> Option<String> {
    let mut found = None;
    for i in 1..w.len() {
        if w[i] == w[i - 1] {
            let mut t = w.to_vec();
            t.remove(i);
            if rank(&t) <= 61 {
                let s = t.iter().collect::<String>();
                if found.as_ref().is_some_and(|x| x != &s) {
                    return None;
                }
                found = Some(s)
            }
        }
    }
    found
}
fn shifted(w: &[char]) -> Option<String> {
    let mut found = None;
    for i in 0..w.len() - 2 {
        let (a, b, c) = (w[i], w[i + 1], w[i + 2]);
        if a == b || b == c || a == c {
            continue;
        }
        let mut t = w.to_vec();
        for _ in 0..2 {
            t[i..i + 3].rotate_left(1);
            if rank(&t) <= 58 {
                let s = t.iter().collect::<String>();
                if found.as_ref().is_some_and(|x| x != &s) {
                    return None;
                }
                found = Some(s);
            }
        }
    }
    found
}
fn rare(w: &[char], missing: bool) -> Option<String> {
    let mut found = None;
    let mut t = w.to_vec();
    for i in 0..w.len() - 1 {
        if w[i] == w[i + 1] {
            continue;
        }
        t.swap(i, i + 1);
        let r = rank(&t);
        if r <= 75 || (missing && w.len() >= 9 && r == 82) {
            if r <= 63 || found.is_some() {
                return None;
            }
            found = Some(t.iter().collect());
        }
        t.swap(i, i + 1);
    }
    if found.is_some() || !missing || w.len() < 8 {
        return found;
    }
    let alphabet = if w[0].is_ascii() {
        "abcdefghijklmnopqrstuvwxyz"
    } else {
        "абвгдеёжзийклмнопрстуфхцчшщъыьэюя"
    };
    for i in 0..=w.len() {
        t.insert(i, ' ');
        for c in alphabet.chars() {
            if i > 0 && w[i - 1] == c {
                continue;
            }
            t[i] = c;
            let r = rank(&t);
            if r <= 75 || (missing && w.len() >= 9 && r == 82) {
                if r < 64 || found.is_some() {
                    return None;
                }
                found = Some(t.iter().collect())
            }
        }
        t.remove(i);
    }
    found
}
fn suggest(w: &[char], original: u8) -> Option<String> {
    let n = w.len();
    let mut q = Query {
        w,
        path: [' '; 28],
        best: String::new(),
        score: 1000,
        second: 1000,
        original,
        limit: match n {
            3 => 46,
            4 => 55,
            5 => 63,
            6 => 71,
            _ => 78,
        },
    };
    let root = root(w);
    q.walk(root, 0, 1, 0, 0, 0);
    if n >= 6 && matches!(original, 99 | 81) {
        let confident = !q.best.is_empty() && q.second - q.score >= 5;
        if confident && q.score - i32::from(freq(&q.best)) <= 5 {
            return Some(q.best);
        }
        if let Some(s) = shifted(w).or_else(|| if !confident { undouble(w) } else { None }) {
            return Some(s);
        }
        if q.best.is_empty() && original == 99 {
            q.walk(root, 0, 2, 0, 0, 0)
        }
    }
    (!q.best.is_empty()
        && q.second - q.score
            >= match n {
                3 => 9,
                4 => 7,
                _ => 5,
            })
    .then_some(q.best)
}

static STRONG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(include_str!("../strong.txt").trim()).unwrap());
#[derive(Default)]
pub struct Spelling {
    known: HashMap<String, String>,
    slang: HashSet<&'static str>,
    custom: HashSet<String>,
}
impl Spelling {
    pub fn new() -> Self {
        let mut s = Self::default();
        for line in include_str!("../rules.txt")
            .lines()
            .chain(include_str!("../lexicon.txt").lines())
        {
            if line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            let Some(first) = parts.next() else { continue };
            if first == "+" {
                s.slang.extend(parts)
            } else {
                for w in parts {
                    s.known.insert(w.to_lowercase(), first.to_lowercase());
                }
            }
        }
        for phrase in include_str!("../phrases.txt").lines() {
            s.known.insert(phrase.replace(' ', ""), phrase.into());
        }
        // Do not touch the large index when initializing the small fixed rules.
        for l in include_str!("../split.txt").lines() {
            let (k, v) = l.split_once('=').unwrap();
            s.known.insert(k.into(), v.into());
        }
        s
    }
    pub fn exceptions(&mut self, text: &str) {
        self.custom = text
            .trim_start_matches('\u{feff}')
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect()
    }
    fn protected(&self, w: &str) -> bool {
        self.custom.contains(w) || self.slang.contains(w) || STRONG.is_match(w)
    }
    fn context(&self, before: &str, w: &str, title: bool) -> Option<(usize, String)> {
        let left = before.to_lowercase();
        let mut it = left.split_whitespace().rev();
        let prev = it.next().unwrap_or("");
        match w {
            "зап" if matches!(prev, "что" | "че" | "чё") => {
                return Some((0, "за".into()))
            }
            "сообщени" => {
                let pre = it.next().unwrap_or("");
                if matches!(prev, "в" | "вк")
                    && matches!(
                        pre,
                        "перейди"
                            | "перейдите"
                            | "зайди"
                            | "зайдите"
                            | "захожу"
                            | "зашёл"
                            | "зашел"
                            | "зашла"
                            | "зайти"
                            | "перейти"
                    )
                {
                    if before.ends_with("вк ") && !title && !self.custom.contains("вк") {
                        return Some(("вк ".len(), "в сообщения".into()));
                    }
                    return Some((0, "сообщения".into()));
                }
                let res = if pre == "в"
                    && matches!(
                        prev,
                        "этом" | "твоём" | "твоем" | "новом" | "моём" | "моем" | "последнем"
                    ) {
                    "сообщении"
                } else if matches!(
                    prev,
                    "все"
                        | "новые"
                        | "мои"
                        | "эти"
                        | "твои"
                        | "два"
                        | "три"
                        | "четыре"
                        | "его"
                        | "ваши"
                ) {
                    "сообщения"
                } else {
                    "сообщение"
                };
                return Some((0, res.into()));
            }
            "бюсервера"
                if matches!(
                    prev,
                    "сообщения"
                        | "сообщение"
                        | "каналы"
                        | "название"
                        | "настройки"
                        | "адрес"
                        | "участники"
                ) =>
            {
                return Some((0, "сервера".into()))
            }
            _ => {}
        }
        if w.ends_with('л') && w.chars().count() >= 6 && matches!(freq(w), 99 | 81) {
            let s = undouble(&w.chars().collect::<Vec<_>>())?;
            if !s.ends_with('л') {
                return None;
            }
            let subject = left.split_whitespace().rev().take(3).find(|x| {
                !matches!(
                    *x,
                    "уже"
                        | "ещё"
                        | "еще"
                        | "тоже"
                        | "же"
                        | "не"
                        | "только"
                        | "снова"
                        | "опять"
                        | "так"
                        | "всё"
                        | "все"
                        | "всё-таки"
                        | "теперь"
                        | "вроде"
                        | "наконец"
                )
            })?;
            if matches!(subject, "я" | "ты" | "он") {
                return Some((0, s));
            }
            if matches!(subject, "мы" | "вы" | "они")
                && w.ends_with("иил")
                && freq(&(s.clone() + "и")) != 99
            {
                return Some((0, s + "и"));
            }
        }
        None
    }
    pub fn fix(&self, before: &str, input: &str) -> Option<(usize, String)> {
        self.fix_with_neighbor(before, input, None)
    }
    fn fix_with_neighbor(
        &self,
        before: &str,
        input: &str,
        following: Option<&str>,
    ) -> Option<(usize, String)> {
        let title = input.chars().next()?.is_uppercase();
        if !input.chars().skip(1).all(|c| c.is_lowercase()) {
            return None;
        }
        let lower = input.to_lowercase();
        let w = lower.as_str();
        let chars: Vec<_> = w.chars().collect();
        let n = chars.len();
        if !(2..=26).contains(&n)
            || !(chars.iter().all(char::is_ascii_lowercase)
                || chars.iter().all(|c| matches!(c, 'а'..='я' | 'ё')))
            || self.protected(w)
        {
            return None;
        }
        let (prefix, mut best) = if following.is_some() {
            if n < 4 || rank(&chars) != 82 || self.known.contains_key(w) {
                return None;
            }
            (0, self.disambiguate(&chars, before, following)?)
        } else if let Some(pair) = self.context(before, w, title) {
            pair
        } else if let Some(v) = self.known.get(w) {
            (0, v.clone())
        } else {
            if n < 3 || chars.windows(3).any(|s| s[0] == s[1] && s[1] == s[2]) {
                return None;
            }
            let r = rank(&chars);
            if r == 82 {
                (0, self.disambiguate(&chars, before, None)?)
            } else {
                if r < 65 || (r != 99 && title) {
                    return None;
                }
                let mut candidate = suggest(&chars, r);
                if matches!(r, 99 | 81) && n >= 7 {
                    candidate = rare(&chars, candidate.is_none()).or(candidate);
                }
                (0, candidate?)
            }
        };
        if self.protected(&best)
            || self.custom.contains(best.split_whitespace().last()?)
            || best == w
        {
            return None;
        }
        if title {
            let c = best.chars().next()?;
            best.replace_range(..c.len_utf8(), &c.to_uppercase().to_string())
        }
        Some((prefix, best))
    }
    fn disambiguate(
        &self,
        chars: &[char],
        before: &str,
        following: Option<&str>,
    ) -> Option<String> {
        if chars.len() < 4 || (following.is_none() && before.trim().is_empty()) {
            return None;
        }
        let candidate = suggest(chars, 99)?;
        crate::context::supports(&candidate, before, following).then_some(candidate)
    }
    pub fn edit(&self, text: &str) -> Option<(String, String)> {
        let base = text.strip_suffix([' ', '\u{a0}'])?;
        let end = base
            .strip_suffix(['.', ',', '!', '?', '…', ':', ';'])
            .unwrap_or(base);
        let word = end
            .rsplit(|c: char| c.is_whitespace() || "(«“\"".contains(c))
            .next()?;
        let left = &end[..end.len() - word.len()];
        let tail = format!("{} ", &base[end.len()..]);
        if let Some((prefix, result)) = self.fix(left, word) {
            return Some((
                format!("{}{}{}", &left[left.len() - prefix..], word, tail),
                result + &tail,
            ));
        }
        // Only replay two plain words in the same alphabet, separated by a
        // single space. No URLs, quotes, line breaks, selections or identifiers.
        if word.is_empty()
            || !word.chars().all(|c| matches!(c,'a'..='z'|'а'..='я'|'ё'))
            || !crate::context::can_follow(word)
            || self.protected(word)
        {
            return None;
        }
        let head = left.strip_suffix([' ', '\u{a0}'])?;
        let prev = head.split_whitespace().next_back()?;
        if !head.ends_with(prev)
            || prev.is_ascii() != word.is_ascii()
            || prev.chars().count() + word.chars().count() > 26
        {
            return None;
        }
        let before = head.strip_suffix(prev)?;
        let (_, fixed) = self.fix_with_neighbor(before, prev, Some(word))?;
        Some((
            format!("{prev} {word}{tail}"),
            format!("{fixed} {word}{tail}"),
        ))
    }
}

#[test]
#[ignore]
fn dictionary() {
    let words = std::fs::read_to_string("dist/data/full.txt").unwrap();
    let mut count = 0;
    for row in words.lines() {
        assert_eq!(freq(&row[1..]), row.as_bytes()[0] - 33, "{row}");
        count += 1;
    }
    assert_eq!(count, 3753125);
}

#[test]
fn additional_forms() {
    let sp = Spelling::new();
    for (word, typo) in [
        ("микроконтроллерами", "микорконтроллерами"),
        ("underestimations", "underestimatinos"),
    ] {
        assert_eq!(freq(word), 82);
        assert!(sp.fix("", word).is_none());
        assert_eq!(sp.fix("", typo), Some((0, word.to_owned())));
    }
}

#[cfg(test)]
pub fn resident_pages() -> (usize, usize) {
    use windows_sys::Win32::System::{ProcessStatus::*, Threading::GetCurrentProcess};
    // x86-64 Windows, 4 KiB image pages. Query residency without dereferencing the index.
    let start = INDEX.as_ptr() as usize;
    let mut pages: Vec<_> = ((start & !4095)..(start + INDEX.len()))
        .step_by(4096)
        .map(|addr| PSAPI_WORKING_SET_EX_INFORMATION {
            VirtualAddress: addr as _,
            ..Default::default()
        })
        .collect();
    unsafe {
        assert_ne!(
            K32QueryWorkingSetEx(
                GetCurrentProcess(),
                pages.as_mut_ptr().cast(),
                std::mem::size_of_val(pages.as_slice()) as u32
            ),
            0
        );
        (
            pages
                .iter()
                .filter(|p| p.VirtualAttributes.Flags & 1 != 0)
                .count(),
            pages.len(),
        )
    }
}

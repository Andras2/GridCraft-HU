//! Hungarian alphabetic ordering for explicit sorting, not formula equality or lookups.
use std::cmp::Ordering;

use crate::{Value, compare_text, sort_compare};

const ALPHABET: &[&str] = &[
    "a", "b", "c", "cs", "d", "dz", "dzs", "e", "f", "g", "gy", "h", "i", "j", "k", "l", "ly", "m", "n", "ny", "o", "ö", "p", "q", "r", "s", "sz", "t", "ty", "u", "ü", "v", "w", "x", "y", "z", "zs",
];
const DIGRAPHS: &[(&str, &str)] = &[
    ("ddzs", "dzs"), ("ccs", "cs"), ("ddz", "dz"), ("ggy", "gy"), ("lly", "ly"),
    ("nny", "ny"), ("ssz", "sz"), ("tty", "ty"), ("zzs", "zs"),
];
const LETTERS: &[&str] = &["dzs", "cs", "dz", "gy", "ly", "ny", "sz", "ty", "zs"];

fn weight(letter: &str) -> u32 {
    ALPHABET.iter().position(|a| *a == letter).map_or_else(
        || letter.chars().next().map_or(0, |c| if c.is_ascii() { c as u32 } else { 512 + c as u32 }),
        |i| 128 + i as u32,
    )
}

/// Primary letters, secondary vowel lengths, and a deterministic lowercase tie-break.
/// Handles Hungarian contractions and doubled contractions, including decomposed Hungarian vowels.
/// Not a general-purpose ICU collation implementation for arbitrary mixed-script text.
pub fn hungarian_sort_key(text: &str) -> (Vec<u32>, Vec<u8>, String) {
    let lower = text.to_lowercase();
    let mut normalized = String::with_capacity(lower.len());
    let mut chars = lower.chars().peekable();
    while let Some(c) = chars.next() {
        let composed = match (c, chars.peek().copied()) {
            ('a', Some('\u{301}')) => Some('á'), ('e', Some('\u{301}')) => Some('é'),
            ('i', Some('\u{301}')) => Some('í'), ('o', Some('\u{301}')) => Some('ó'),
            ('u', Some('\u{301}')) => Some('ú'), ('o', Some('\u{308}')) => Some('ö'),
            ('u', Some('\u{308}')) => Some('ü'), ('o', Some('\u{30b}')) => Some('ő'),
            ('u', Some('\u{30b}')) => Some('ű'), _ => None,
        };
        if let Some(ch) = composed { let _ = chars.next(); normalized.push(ch); } else { normalized.push(c); }
    }
    let mut primary = Vec::new();
    let mut secondary = Vec::new();
    let mut rest = normalized.as_str();
    while !rest.is_empty() {
        if let Some(&(written, letter)) = DIGRAPHS.iter().find(|(written, _)| rest.starts_with(*written)) {
            primary.extend([weight(letter); 2]);
            secondary.extend([0; 2]);
            rest = &rest[written.len()..];
        } else if let Some(&letter) = LETTERS.iter().find(|letter| rest.starts_with(**letter)) {
            primary.push(weight(letter));
            secondary.push(0);
            rest = &rest[letter.len()..];
        } else if let Some(c) = rest.chars().next() {
            let (base, long) = match c {
                'á' => ('a', 1), 'é' => ('e', 1), 'í' => ('i', 1), 'ó' => ('o', 1),
                'ő' => ('ö', 1), 'ú' => ('u', 1), 'ű' => ('ü', 1), _ => (c, 0),
            };
            let mut buf = [0; 4];
            primary.push(weight(base.encode_utf8(&mut buf)));
            secondary.push(long);
            rest = &rest[c.len_utf8()..];
        }
    }
    (primary, secondary, normalized)
}

pub fn compare_text_in_region(a: &str, b: &str, hungarian: bool) -> Ordering {
    if hungarian { hungarian_sort_key(a).cmp(&hungarian_sort_key(b)) } else { compare_text(a, b) }
}

/// Keep the existing type and blank order; only the ordering of two text values changes.
pub fn sort_compare_in_region(a: &Value, b: &Value, hungarian: bool) -> Ordering {
    match (a, b) {
        (Value::Text(a), Value::Text(b)) if hungarian => compare_text_in_region(a, b, true),
        _ => sort_compare(a, b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hungarian_collation() {
        let expected = ["a", "á", "c", "cs", "ccs", "d", "dz", "dzs", "ddzs", "g", "gy", "l", "ly", "n", "ny", "o", "ó", "ö", "ő", "p", "s", "sz", "t", "ty", "u", "ú", "ü", "ű", "z", "zs"];
        let mut words = expected;
        words.reverse();
        words.sort_by_cached_key(|w| hungarian_sort_key(w));
        assert_eq!(words, expected);
        assert_eq!(hungarian_sort_key("Ő"), hungarian_sort_key("o\u{30b}"));
        assert_eq!(hungarian_sort_key("asszony").0, hungarian_sort_key("aszszony").0);
        assert_eq!(compare_text_in_region("Gy", "gy", true), Ordering::Equal);
        assert_eq!(compare_text_in_region("ö", "p", true), Ordering::Less);
        assert_eq!(compare_text_in_region("cs", "cz", false), compare_text("cs", "cz"));
        assert_eq!(sort_compare_in_region(&Value::Empty, &Value::text("a"), true), Ordering::Greater);
    }
}

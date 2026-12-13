//! Spelling: checks text cells against the system word list (`/usr/share/dict/words` on macOS
//! and Linux; nothing is bundled) plus a user dictionary kept in the engine preferences.

use std::collections::HashSet;
use std::sync::OnceLock;

use gridcraft_core::{RangeRef, Value};
use serde_json::{Value as Json, json};

use super::{CommandSpec, EngineError, Result, Session, bad, bool_param, cell_param, cmd, has_doc, ok, str_param, target_range, target_sheet};

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "review.spelling", "Spelling", ["Review", "Proofing"], Some("F7"), "{range?, sheet?} → misspelled words with cells and suggestions", has_doc, spelling),
        cmd!(noundo "review.addToDictionary", "Add to Dictionary", [], None, "{word}", has_doc, add_word),
        cmd!("review.changeSpelling", "Change", [], None, "{cell, word, to, all?: bool}", has_doc, change),
        cmd!(query "review.thesaurus", "Thesaurus", ["Review", "Proofing"], None, "{word} → related words (words sharing the stem in the dictionary)", has_doc, thesaurus),
    ]
}

fn dictionary() -> &'static HashSet<String> {
    static DICT: OnceLock<HashSet<String>> = OnceLock::new();
    DICT.get_or_init(|| {
        #[cfg(target_arch = "wasm32")]
        {
            HashSet::new()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut set = HashSet::new();
            for path in ["/usr/share/dict/words", "/usr/share/dict/american-english", "/usr/share/dict/british-english"] {
                if let Ok(text) = std::fs::read_to_string(path) {
                    for w in text.lines().take(2_000_000) {
                        set.insert(w.trim().to_lowercase());
                    }
                    break;
                }
            }
            set
        }
    })
}

fn known(s: &Session, w: &str) -> bool {
    let l = w.to_lowercase();
    let dict = dictionary();
    if dict.contains(&l) || s.prefs.user_dictionary.iter().any(|u| u.eq_ignore_ascii_case(w)) {
        return true;
    }
    // Simple inflections the list doesn't spell out.
    for suf in ["s", "es", "ed", "ing", "ly", "er", "ers", "'s"] {
        if let Some(stem) = l.strip_suffix(suf)
            && stem.len() > 2
            && (dict.contains(stem) || dict.contains(&format!("{stem}e")))
        {
            return true;
        }
    }
    if let Some(stem) = l.strip_suffix("ies")
        && dict.contains(&format!("{stem}y"))
    {
        return true;
    }
    false
}

/// Longest word we generate suggestions for. Candidate text grows with the square of the word length, so longer
/// tokens (no real word is this long) get no suggestions instead of an unbounded allocation.
const MAX_SUGGEST_LEN: usize = 64;

fn edits1(w: &str) -> Vec<String> {
    if w.chars().count() > MAX_SUGGEST_LEN {
        return Vec::new();
    }
    let chars: Vec<char> = w.chars().collect();
    let mut out = Vec::new();
    let letters = "abcdefghijklmnopqrstuvwxyz";
    for i in 0..=chars.len() {
        if i < chars.len() {
            let mut d = chars.clone();
            d.remove(i);
            out.push(d.iter().collect());
            if i + 1 < chars.len() {
                let mut t = chars.clone();
                t.swap(i, i + 1);
                out.push(t.iter().collect());
            }
            for c in letters.chars() {
                let mut r = chars.clone();
                r[i] = c;
                out.push(r.iter().collect());
            }
        }
        for c in letters.chars() {
            let mut ins = chars.clone();
            ins.insert(i, c);
            out.push(ins.iter().collect());
        }
    }
    out
}

fn suggestions(w: &str) -> Vec<String> {
    let dict = dictionary();
    let l = w.to_lowercase();
    let mut out: Vec<String> = edits1(&l).into_iter().filter(|c| dict.contains(c)).collect();
    out.sort();
    out.dedup();
    out.truncate(6);
    // Keep the original capitalisation.
    let cap = w.chars().next().is_some_and(char::is_uppercase);
    out.into_iter()
        .map(|s| {
            if cap {
                let mut c = s.chars();
                c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or(s)
            } else {
                s
            }
        })
        .collect()
}

/// Decode one response per alphabetic word. Reject incomplete/unexpected output rather
/// than silently reporting that a document contains no errors.
#[cfg(any(not(target_arch = "wasm32"), test))]
fn hunspell_results(output: &str, count: usize) -> Option<Vec<Option<Vec<String>>>> {
    let mut lines = output.lines();
    if !lines.next()?.starts_with("@(#)") { return None; }
    let mut results = Vec::new();
    for line in lines.filter(|line| !line.trim().is_empty()) {
        let result = match line.as_bytes().first()? {
            b'*' | b'+' | b'-' => None,
            b'#' => Some(Vec::new()),
            b'&' | b'?' => Some(line.split_once(':')?.1.split(',').map(str::trim)
                .filter(|s| !s.is_empty()).take(6).map(str::to_owned).collect()),
            _ => return None,
        };
        results.push(result);
    }
    (results.len() == count).then_some(results)
}

const HU_DICTIONARY_ERROR: &str = "Hungarian spelling requires Hunspell and the hu_HU dictionary. Install both and try again.";
const HU_SPELL_LIMIT: usize = 50_000;

#[cfg(not(target_arch = "wasm32"))]
fn check_hungarian_words(words: &[String]) -> Result<Vec<Option<Vec<String>>>> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    // Use a locally installed executable, never a shell or a network service. The optional
    // environment values are explicit administrator/user configuration, not workbook data.
    let exe = std::env::var_os("GRIDCRAFT_HUNSPELL").unwrap_or_else(|| "hunspell".into());
    let dict = std::env::var_os("GRIDCRAFT_HUNSPELL_HU_DICT").unwrap_or_else(|| "hu_HU".into());
    let missing = || EngineError::Other(HU_DICTIONARY_ERROR.into());
    let mut cmd = Command::new(exe);
    cmd.args(["-a", "-i", "UTF-8", "--no-default-personal", "-d"]).arg(dict)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let mut child = cmd.spawn().map_err(|_| missing())?;
    let mut input = child.stdin.take().ok_or_else(missing)?;
    // Write while wait_with_output drains stdout, avoiding a full-pipe deadlock.
    let output = std::thread::scope(|scope| {
        let writer = scope.spawn(move || -> std::io::Result<()> {
            for word in words {
                // The caller supplies alphabetic tokens only; ^ forces literal input in -a mode.
                writeln!(input, "^{word}")?;
            }
            Ok(())
        });
        let output = child.wait_with_output().map_err(|_| missing());
        writer.join().map_err(|_| missing())?.map_err(|_| missing())?;
        output
    })?;
    if !output.status.success() { return Err(missing()); }
    let text = std::str::from_utf8(&output.stdout).map_err(|_| missing())?;
    hunspell_results(text, words.len()).ok_or_else(missing)
}

#[cfg(target_arch = "wasm32")]
fn check_hungarian_words(_words: &[String]) -> Result<Vec<Option<Vec<String>>>> {
    Err(EngineError::Other(HU_DICTIONARY_ERROR.into()))
}

fn hungarian_spelling(s: &Session, si: usize, scope: RangeRef) -> Result<Json> {
    let sh = s.doc()?.wb.sheet(si).ok_or(EngineError::NoDocument)?;
    let mut locations = Vec::new();
    let mut unique = std::collections::BTreeSet::new();
    let custom: HashSet<String> = s.prefs.user_dictionary.iter().map(|w| w.to_lowercase()).collect();
    for (c, cell) in sh.cells.iter_range(scope) {
        if cell.formula.is_some() { continue; }
        let Value::Text(t) = &cell.value else { continue };
        for w in t.split(|ch: char| !ch.is_alphabetic()) {
            if w.chars().count() < 2 || custom.contains(&w.to_lowercase()) { continue; }
            if w.chars().count() > 128 || locations.len() >= HU_SPELL_LIMIT {
                return Err(EngineError::Other("Too much text for one spelling check. Select a smaller range.".into()));
            }
            unique.insert(w.to_owned());
            locations.push((c.a1(), w.to_owned()));
        }
    }
    if locations.is_empty() { return Ok(json!({"issues": [], "done": true})); }
    let words: Vec<_> = unique.into_iter().collect();
    let checked = check_hungarian_words(&words)?;
    let by_word: std::collections::HashMap<_, _> = words.into_iter().zip(checked).collect();
    let issues: Vec<_> = locations.into_iter().filter_map(|(cell, word)| {
        let suggestions = by_word.get(&word)?.as_ref()?;
        Some(json!({"cell": cell, "word": word, "suggestions": suggestions}))
    }).take(500).collect();
    Ok(json!({"issues": issues, "done": issues.is_empty()}))
}

fn spelling(s: &mut Session, p: &Json) -> Result<Json> {
    let si = target_sheet(s, p)?;
    let d = s.doc()?;
    let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
    let scope = match str_param(p, "range") {
        Some(_) => target_range(s, p)?,
        None => sh.used_range().unwrap_or(RangeRef::cell(d.selection.active)),
    };
    if d.wb.region.tag == "hu-HU" { return hungarian_spelling(s, si, scope); }
    if dictionary().is_empty() {
        return Err(EngineError::Other("No dictionary is available on this system (GridCraft uses the system word list).".into()));
    }
    let mut issues = Vec::new();
    for (c, cell) in sh.cells.iter_range(scope) {
        if cell.formula.is_some() {
            continue;
        }
        let Value::Text(t) = &cell.value else { continue };
        for w in t.split(|ch: char| !(ch.is_alphabetic() || ch == '\'')) {
            let w = w.trim_matches('\'');
            if w.chars().count() < 2 || w.chars().all(char::is_uppercase) || !w.is_ascii() {
                continue;
            }
            if !known(s, w) {
                issues.push(json!({"cell": c.a1(), "word": w, "suggestions": suggestions(w)}));
            }
        }
        if issues.len() >= 500 {
            break;
        }
    }
    Ok(json!({"issues": issues, "done": issues.is_empty()}))
}

fn add_word(s: &mut Session, p: &Json) -> Result<Json> {
    let w = str_param(p, "word").ok_or_else(|| bad("review.addToDictionary", "missing `word`"))?.to_string();
    if !s.prefs.user_dictionary.iter().any(|u| u.to_lowercase() == w.to_lowercase()) {
        s.prefs.user_dictionary.push(w);
    }
    ok()
}

fn change(s: &mut Session, p: &Json) -> Result<Json> {
    let word = str_param(p, "word").ok_or_else(|| bad("review.changeSpelling", "missing `word`"))?.to_string();
    let to = str_param(p, "to").ok_or_else(|| bad("review.changeSpelling", "missing `to`"))?.to_string();
    if bool_param(p, "all").unwrap_or(false) {
        return s.execute("edit.replace", json!({"what": word, "with": to, "matchCase": true, "all": true}));
    }
    let c = cell_param(s, p, "cell")?.ok_or_else(|| bad("review.changeSpelling", "missing `cell`"))?;
    let text = s.doc()?.wb.active().and_then(|sh| sh.cell(c)).map(|x| x.input_text()).unwrap_or_default();
    s.execute("cell.set", json!({"cell": c.a1(), "input": text.replacen(&word, &to, 1)}))
}

fn thesaurus(_: &mut Session, p: &Json) -> Result<Json> {
    let w = str_param(p, "word").unwrap_or("").to_lowercase();
    if w.len() < 3 {
        return Ok(json!([]));
    }
    let stem: String = w.chars().take(w.chars().count().saturating_sub(2).max(3)).collect();
    let mut related: Vec<&String> = dictionary().iter().filter(|d| d.starts_with(&stem) && **d != w && d.len() <= w.len() + 4).collect();
    related.sort();
    related.truncate(20);
    Ok(json!(related))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hungarian_spelling_protocol() {
        let output = "@(#) Hunspell test\n*\n\n& tükörfurogép 2 0: tükörfúrógép, tükör\n\n# hibaszó 0\n\n";
        assert_eq!(hunspell_results(output, 3), Some(vec![None, Some(vec!["tükörfúrógép".into(), "tükör".into()]), Some(vec![])]));
        assert!(hunspell_results(output, 4).is_none());
        assert!(hunspell_results("", 0).is_none());
    }

    #[test]
    fn edits1_is_capped_for_very_long_words() {
        assert_eq!(edits1("helo").len(), 54 * 4 + 25);
        assert_eq!(edits1(&"a".repeat(MAX_SUGGEST_LEN)).len(), 54 * MAX_SUGGEST_LEN + 25);
        assert!(edits1(&"a".repeat(MAX_SUGGEST_LEN + 1)).is_empty());
        assert!(edits1(&"a".repeat(1_000_000)).is_empty());
    }
}

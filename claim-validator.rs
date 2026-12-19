// Measured-reference claim validator. Standard library only.
// A reference passes only when every numeric token in it has a ledger
// row, every ledger claim still stands in the text in its exact
// context, every source needle still stands in the original record,
// and no forbidden over-scoped, traction, release, or private phrase
// appears. Unknown numbers are refused, never read as harmless.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        ("census", "census-cost-follows-entries.md"),
        ("readings", "five-readings-that-lie.md"),
        ("homelab", "homelab-2026-12-12/homelab-readings-reference.md"),
    ]
}

fn normalize(s: &str) -> String {
    // Invisible joiners / soft hyphen must not split a forbidden phrase.
    let cleaned: String = s.chars().map(|c| if matches!(c, '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{feff}' | '\u{00ad}') { ' ' } else { c }).collect();
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn valid_timestamp(s: &str) -> bool {
    // Strict shapes only, as used in the real ledger: YYYY-MM-DD,
    // YYYY-MM-DDTHH:MMZ, YYYY-MM-DDTHH:MM:SSZ, with a real calendar
    // date (leap years included) and in-range clock fields.
    // Wave A 2026-12-15: the prior shape check accepted 2026-99-99Tjunk.
    let b = s.as_bytes();
    let num = |a: usize, n: usize| -> Option<u32> {
        let t = s.get(a..a + n)?;
        if t.bytes().all(|c| c.is_ascii_digit()) { t.parse().ok() } else { None }
    };
    if !(s.len() == 10 || s.len() == 17 || s.len() == 20) { return false; }
    if b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') { return false; }
    let (y, m, d) = match (num(0,4), num(5,2), num(8,2)) { (Some(y),Some(m),Some(d)) => (y,m,d), _ => return false };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = [31, if leap {29} else {28},31,30,31,30,31,31,30,31,30,31];
    if m == 0 || m > 12 || d == 0 || d > days[(m-1) as usize] { return false; }
    if s.len() == 10 { return true; }
    if b.get(10) != Some(&b'T') || b.get(13) != Some(&b':') || b.last() != Some(&b'Z') { return false; }
    let (hh, mm) = match (num(11,2), num(14,2)) { (Some(a),Some(c)) => (a,c), _ => return false };
    if hh > 23 || mm > 59 { return false; }
    if s.len() == 17 { return true; }
    b.get(16) == Some(&b':') && matches!(num(17,2), Some(v) if v <= 59)
}

fn read_source(root: &Path, rel: &str) -> Option<String> {
    // Wave A 2026-12-15: component checks alone let a symlink inside
    // the root point outside it. Canonicalize both and require the
    // real path to stay under the real root.
    let root = fs::canonicalize(root).ok()?;
    let path = fs::canonicalize(root.join(rel)).ok()?;
    if !path.starts_with(&root) { return None; }
    fs::read_to_string(path).ok()
}

fn token_counts(text: &str) -> BTreeMap<String, usize> {
    let c: Vec<char> = text.chars().collect();
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    let mut i = 0;
    while i < c.len() {
        let prev_ok = i == 0 || !(c[i - 1].is_alphanumeric() || c[i - 1] == '_');
        if c[i].is_numeric() && prev_ok {
            let mut j = i;
            while j < c.len()
                && (c[j].is_numeric()
                    || (matches!(c[j], ',' | '.' | '-' | '_')
                        && j + 1 < c.len()
                        && c[j + 1].is_numeric()))
            {
                j += 1;
            }
            // Scientific notation is one token, never a ledgered mantissa alone.
            if j < c.len() && matches!(c[j], 'e' | 'E') {
                let mut k = j + 1;
                if k < c.len() && matches!(c[k], '+' | '-') { k += 1; }
                if k < c.len() && c[k].is_ascii_digit() {
                    while k < c.len() && c[k].is_ascii_digit() { k += 1; }
                    j = k;
                }
            }
            *out.entry(c[i..j].iter().collect()).or_insert(0) += 1;
            i = j;
        } else if c[i].is_alphabetic() && prev_ok {
            // 2026-12-15: a word carrying a digit run of two or more
            // (x999) is a numeric claim, not a name. Single-digit names
            // in the real references (ext4, man3, man7) stay names;
            // x9 remains a named limit.
            let mut j = i;
            while j < c.len() && (c[j].is_alphanumeric() || c[j] == '_') { j += 1; }
            let mut run = 0; let mut longest = 0;
            for ch in &c[i..j] { if ch.is_numeric() { run += 1; longest = longest.max(run); } else { run = 0; } }
            if longest >= 2 { *out.entry(c[i..j].iter().collect()).or_insert(0) += 1; }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn tokens(text: &str) -> BTreeSet<String> { token_counts(text).into_keys().collect() }

fn joined_names(text: &str) -> BTreeMap<String, usize> {
    // Words whose longest digit run is one (ext4, man3, x9, a1b2):
    // not numeric tokens, but each must be a ledgered NAME with a count.
    let c: Vec<char> = text.chars().collect();
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    let mut i = 0;
    while i < c.len() {
        let prev_ok = i == 0 || !(c[i - 1].is_alphanumeric() || c[i - 1] == '_');
        if c[i].is_alphabetic() && prev_ok {
            let mut j = i;
            while j < c.len() && (c[j].is_alphanumeric() || c[j] == '_') { j += 1; }
            let (mut run, mut longest) = (0, 0);
            for ch in &c[i..j] { if ch.is_numeric() { run += 1; longest = longest.max(run); } else { run = 0; } }
            if longest == 1 { *out.entry(c[i..j].iter().collect()).or_insert(0) += 1; }
            i = j;
        } else { i += 1; }
    }
    out
}

fn raw_units(text: &str) -> Vec<String> {
    // Every unit, numeric or not: a line, or a sentence inside a line
    // (boundary = . ? ! followed by space or newline, so decimals
    // stay whole), normalized, non-empty.
    let c: Vec<char> = text.chars().collect();
    let mut units: Vec<String> = Vec::new();
    let mut cur = String::new();
    for i in 0..c.len() {
        if c[i] == '\n' { units.push(std::mem::take(&mut cur)); continue; }
        cur.push(c[i]);
        if matches!(c[i], '.' | '?' | '!') && c.get(i + 1).map_or(true, |n| n.is_whitespace()) {
            cur.pop(); units.push(std::mem::take(&mut cur));
        }
    }
    units.push(cur);
    units.iter().map(|u| normalize(u)).filter(|u| !u.is_empty()).collect()
}

fn context_sequence(text: &str) -> Vec<String> {
    // Exact context for every numeric unit. Non-numeric prose stays
    // free here; prose_units below pins the bounded part of it.
    raw_units(text).into_iter().filter(|u| !token_counts(u).is_empty()).collect()
}

fn context_units(text: &str) -> BTreeMap<String, usize> {
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    for u in context_sequence(text) { *out.entry(u).or_insert(0) += 1; }
    out
}

fn prose_blocks(text: &str) -> Vec<String> {
    // The blank-line blocks of a file, fence-aware, shared by
    // prose_sequence and prose_positions so both walks see the same
    // blocks in the same order.
    let mut blocks: Vec<String> = Vec::new();
    let mut cur: Vec<&str> = Vec::new();
    // Fenced code (``` or ~~~, same fence shape as heading_sequence)
    // carries no prose: a fenced comment edit stayed free before this
    // rule and stays free under it.
    let mut fence: Option<(char, usize)> = None;
    for line in text.lines() {
        let trimmed = line.trim_start_matches(' ');
        let indent = line.len() - trimmed.len();
        let mut fenced_line = false;
        if indent <= 3 {
            if let Some(c) = trimmed.chars().next().filter(|c| matches!(c, '`' | '~')) {
                let n = trimmed.chars().take_while(|x| *x == c).count();
                if n >= 3 {
                    match fence {
                        None => fence = Some((c, n)),
                        Some((fc, fn_)) if c == fc && n >= fn_ => fence = None,
                        _ => {}
                    }
                    fenced_line = true;
                }
            }
        }
        if fenced_line || fence.is_some() { continue; }
        if line.trim().is_empty() {
            if !cur.is_empty() { blocks.push(cur.join("\n")); cur.clear(); }
        } else { cur.push(line); }
    }
    if !cur.is_empty() { blocks.push(cur.join("\n")); }
    blocks
}

fn prose_sequence(text: &str) -> Vec<String> {
    // 2026-12-17 second pass (copy only, not adopted): the pinned
    // prose units of a file in document order, as "<sorted distinct
    // numeric tokens of its block> :: <exact unit>" keys. prose_units
    // below folds this into the PROSE multiset; PROSEORDER rows pin
    // this sequence whole, the same shape that closed the numeric
    // reorder gap (ORDER beside CONTEXT).
    let mut out: Vec<String> = Vec::new();
    for block in &prose_blocks(text) {
        let toks = tokens(block);
        if toks.is_empty() { continue; }
        let sig = toks.iter().cloned().collect::<Vec<_>>().join(",");
        for u in raw_units(block) {
            if token_counts(&u).is_empty() && u.chars().any(|c| c.is_alphabetic()) {
                out.push(format!("{sig} :: {u}"));
            }
        }
    }
    out
}

fn prose_positions(text: &str) -> Vec<(usize, String)> {
    // 2026-12-19 third pass (copy only, not adopted): for each pinned
    // prose occurrence, in the same document order as prose_sequence,
    // the number of numeric units standing before it inside its own
    // block, beside its PROSE key. PROSEORDER pins prose-to-prose
    // order only, so a pinned sentence that crossed a numeric unit
    // while keeping its place among the prose units passed unseen;
    // PROSEPOS rows pin this anchor per occurrence, the same indexed
    // shape as ORDER and PROSEORDER. Crossing a letter-free,
    // number-free unit changes no anchor and stays free, as do prose
    // units in number-free blocks (they are not pinned at all).
    let mut out: Vec<(usize, String)> = Vec::new();
    for block in &prose_blocks(text) {
        let toks = tokens(block);
        if toks.is_empty() { continue; }
        let sig = toks.iter().cloned().collect::<Vec<_>>().join(",");
        let mut anchor = 0usize;
        for u in raw_units(block) {
            if !token_counts(&u).is_empty() {
                anchor += 1;
            } else if u.chars().any(|c| c.is_alphabetic()) {
                out.push((anchor, format!("{sig} :: {u}")));
            }
        }
    }
    out
}

fn prose_units(text: &str) -> BTreeMap<String, usize> {
    // 2026-12-17 (copy only, not adopted): non-numeric prose swap,
    // bounded. A non-numeric unit (line or sentence, normalized, at
    // least one letter) that shares a blank-line block with at least
    // one numeric unit is pinned under the key "<sorted distinct
    // numeric tokens of its block> :: <exact unit>", with multiplicity.
    // Prose in blocks with no numeric unit stays free, so ordinary
    // wording outside the measured blocks is not frozen. The block
    // signature in the key means moving a pinned unit into a different
    // block changes its key and refuses. Order inside a block was
    // still free under this multiset alone; PROSEORDER rows now pin
    // prose_sequence whole, and PROSEPOS rows pin each occurrence's
    // position among its block's numeric units. Still free by
    // design: prose in number-free blocks, and units with no letter
    // (a bare rule or marker line).
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    for u in prose_sequence(text) { *out.entry(u).or_insert(0) += 1; }
    out
}

fn thematic_break(trimmed: &str) -> bool {
    let marks: Vec<char> = trimmed.chars().filter(|c| !matches!(c, ' ' | '\t')).collect();
    marks.len() >= 3 && matches!(marks[0], '*' | '-' | '_') && marks.iter().all(|c| *c == marks[0])
}

fn list_marker(trimmed: &str) -> bool {
    let c: Vec<char> = trimmed.chars().collect();
    if matches!(c.first(), Some('-' | '+' | '*'))
        && c.get(1).map_or(true, |x| matches!(x, ' ' | '\t')) { return true; }
    let digits = c.iter().take_while(|x| x.is_ascii_digit()).count();
    (1..=9).contains(&digits) && matches!(c.get(digits), Some('.' | ')'))
        && c.get(digits + 1).map_or(true, |x| matches!(x, ' ' | '\t'))
}

fn heading_sequence(text: &str) -> Vec<String> {
    // 2026-12-16: ATX headings pinned as "<numeric units before>:<exact
    // normalized line>", in sequence. ORDER alone let Verified/Caveats swap
    // labels, and let a heading move across the numbers it scopes while the
    // heading sequence stayed the same; the units-before anchor refuses
    // both. Up to three leading spaces, one to six hashes, whitespace or
    // end after them (CommonMark ATX shape); fenced code (``` or ~~~, a
    // close needs the same mark at least as long) carries no headings, so
    // an unclosed fence that swallows a heading is refused too.
    // 2026-12-16 late: setext headings pinned in the same sequence as
    // "<units before the paragraph>:<normalized paragraph> <exact
    // underline>". Supported subset, exact: a run of one or more paragraph
    // lines (each at most three leading spaces, no tab lead, not blank,
    // ATX, fence, thematic break, list marker, or blockquote) immediately
    // followed by an underline of at most three leading spaces, one or
    // more of a single = or -, and optional trailing spaces or tabs.
    // The underline wins over the thematic-break and list readings when a
    // paragraph stands before it, as in CommonMark; dashes after a blank
    // stay a thematic break, and a table separator carrying pipes is never
    // an underline. No front-matter extension: a closing --- after
    // front-matter lines pins those lines, so a deliberate edit there
    // updates the ledger too. Outside the subset, still free: setext in a
    // blockquote or after a list line, tab-led text, a multiline paragraph
    // whose continuation is indented four or more, HTML blocks and link
    // reference definitions read as paragraph lines, and non-numeric prose.
    let mut out: Vec<String> = Vec::new();
    let mut units = 0usize;
    let mut fence: Option<(char, usize)> = None;
    let mut paragraph: Vec<String> = Vec::new();
    let mut paragraph_anchor = 0usize;
    for line in text.lines() {
        let trimmed = line.trim_start_matches(' ');
        let indent = line.len() - trimmed.len();
        let mut fenced_line = false;
        if indent <= 3 {
            if let Some(c) = trimmed.chars().next().filter(|c| matches!(c, '`' | '~')) {
                let n = trimmed.chars().take_while(|x| *x == c).count();
                if n >= 3 {
                    match fence {
                        None => fence = Some((c, n)),
                        Some((fc, fn_)) if c == fc && n >= fn_ => fence = None,
                        _ => {}
                    }
                    fenced_line = true;
                }
            }
        }
        if fenced_line || fence.is_some() || line.trim().is_empty()
            || indent > 3 || trimmed.starts_with('\t') {
            paragraph.clear();
        } else {
            let underline = trimmed.trim_end_matches([' ', '\t']);
            let is_underline = !underline.is_empty()
                && (underline.chars().all(|c| c == '=') || underline.chars().all(|c| c == '-'));
            let hashes = trimmed.chars().take_while(|c| *c == '#').count();
            if is_underline && !paragraph.is_empty() {
                out.push(format!("{paragraph_anchor}:{} {underline}", paragraph.join(" ")));
                paragraph.clear();
            } else if (1..=6).contains(&hashes)
                && trimmed[hashes..].chars().next().map_or(true, |c| c.is_whitespace()) {
                out.push(format!("{units}:{}", normalize(line)));
                paragraph.clear();
            } else if thematic_break(trimmed) || list_marker(trimmed) || trimmed.starts_with('>') {
                paragraph.clear();
            } else {
                let normalized = normalize(line);
                if normalized.is_empty() {
                    paragraph.clear();
                } else {
                    if paragraph.is_empty() { paragraph_anchor = units; }
                    paragraph.push(normalized);
                }
            }
        }
        units += context_sequence(line).len();
    }
    out
}

fn canonical_index(s: &str) -> Option<usize> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0')) { return None; }
    s.parse().ok()
}

fn canonical_count(scope: &str) -> Option<usize> {
    let v = scope.strip_prefix("count=")?;
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) || (v.len() > 1 && v.starts_with('0')) { return None; }
    v.parse().ok()
}

const NEG_BEFORE: &[&str] = &["false that","not true","never true","is not the case","no longer true","following is false","following claim is false","claims are false","false claims","false examples","do not believe","don't believe","contrary to the claim","untrue that","it is untrue","denied that","no evidence that","incorrect that","wrong to say","myth that","falsely claim","was retracted","has been retracted","debunked","not the case that","never happened"];
const NEG_AFTER: &[&str] = &["is false","is untrue","was retracted","has been retracted","is incorrect","never happened","is a myth","is not true","no longer true"];

fn fold_apostrophes(s: &str) -> String {
    // 2026-12-16: negation windows only. "Don\u{2019}t believe" rode past
    // the straight-apostrophe marker; the apostrophe shapes a writer or an
    // editor actually produces fold to ' before marker matching. Never
    // applied in normalize(): claims, contexts, and forbidden phrases stay
    // byte-exact, so a curly apostrophe inside a ledgered claim still
    // refuses (planted both ways).
    s.chars().map(|c| if matches!(c, '\u{2018}' | '\u{2019}' | '\u{02bc}' | '\u{2032}' | '\u{ff07}' | '\u{0060}' | '\u{00b4}') { '\'' } else { c }).collect()
}

fn occurrences_unnegated(text: &str, needle: &str) -> (usize, usize) {
    // (occurrences, negated occurrences). Slices are taken from the
    // normalized text itself before lowercasing, so a character whose
    // lowercase changes byte length cannot misalign the window.
    let (t, v) = (normalize(text), normalize(needle));
    if v.is_empty() { return (0, 0); }
    let (mut n, mut neg, mut from) = (0, 0, 0);
    while let Some(rel) = t[from..].find(&v) {
        let at = from + rel; let end = at + v.len(); n += 1;
        let bstart = t[..at].char_indices().rev().nth(239).map(|(i,_)| i).unwrap_or(0);
        let before = fold_apostrophes(&t[bstart..at].to_lowercase());
        let aend = t[end..].char_indices().nth(100).map(|(i,_)| end + i).unwrap_or(t.len());
        let after = fold_apostrophes(&t[end..aend].to_lowercase());
        if NEG_BEFORE.iter().any(|m| before.contains(m)) || NEG_AFTER.iter().any(|m| after.contains(m)) { neg += 1; }
        from = end;
    }
    if neg == 0 && structural_negation(text, &v) { neg = 1; }
    (n, neg)
}

// Forward-framing subset of NEG_BEFORE, exact: markers that name what
// follows them, so they can govern the next block. No new vocabulary.
const NEG_FRAMING: &[&str] = &["following is false","following claim is false","claims are false","false claims","false examples","do not believe","don't believe"];

fn structural_negation(text: &str, v: &str) -> bool {
    // 2026-12-16 parallel: distant negation, bounded by blank-line
    // blocks instead of a wider char window. The listed markers count
    // at any distance inside the occurrence's own block, directionally
    // (NEG_BEFORE only before it, NEG_AFTER only after it), and a
    // forward-framing marker in the block immediately before it counts
    // too. Nothing wider: a non-framing marker in the previous block,
    // framing two blocks away, a marker in the next block past the
    // 100-char window, unlisted or hypothetical words, and a needle
    // spanning a blank line all stay with the char windows alone.
    // A block is lines separated by one or more blank lines; a heading
    // with no blank line after it shares its block, and headings stay
    // pinned by HEADING rows regardless. Cost, planted: a listed
    // marker about a different claim in the same block refuses until
    // the prose is split into its own block.
    let mut blocks: Vec<String> = Vec::new();
    let mut cur: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !cur.is_empty() { blocks.push(normalize(&cur.join(" "))); cur.clear(); }
        } else { cur.push(line); }
    }
    if !cur.is_empty() { blocks.push(normalize(&cur.join(" "))); }
    for (i, block) in blocks.iter().enumerate() {
        let mut from = 0;
        while let Some(rel) = block[from..].find(v) {
            let at = from + rel; let end = at + v.len();
            let before = fold_apostrophes(&block[..at].to_lowercase());
            let after = fold_apostrophes(&block[end..].to_lowercase());
            if NEG_BEFORE.iter().any(|m| before.contains(m))
                || NEG_AFTER.iter().any(|m| after.contains(m)) { return true; }
            if i > 0 {
                let prev = fold_apostrophes(&blocks[i - 1].to_lowercase());
                if NEG_FRAMING.iter().any(|m| prev.contains(m)) { return true; }
            }
            from = end;
        }
    }
    false
}

fn claim_stands(text: &str, claim: &str) -> bool {
    let (n, neg) = occurrences_unnegated(text, claim);
    n > 0 && neg == 0
}

struct Row {
    kind: String,
    file: String,
    value: String,
    source: String,
    timestamp: String,
    scope: String,
    needle: String,
}

fn validate(refs: &Path, ledger: &Path, source_root: &Path) -> (bool, String) {
    let mut errors: Vec<String> = Vec::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (id, rel) in files() {
        match fs::read_to_string(refs.join(rel)) {
            Ok(t) => {
                texts.insert(id.to_string(), t);
            }
            Err(e) => errors.push(format!("UNREADABLE {id} {e}")),
        }
    }
    let ledger_text = match fs::read_to_string(ledger) {
        Ok(t) => t,
        Err(e) => return (false, format!("REFUSED\nUNREADABLE ledger {e}\n")),
    };
    let mut rows: Vec<Row> = Vec::new();
    for (n, line) in ledger_text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() != 7 {
            errors.push(format!("BAD_LEDGER line {} fields {}", n + 1, f.len()));
            continue;
        }
        rows.push(Row {
            kind: f[0].into(),
            file: f[1].into(),
            value: f[2].into(),
            source: f[3].into(),
            timestamp: f[4].into(),
            scope: f[5].into(),
            needle: f[6].into(),
        });
    }
    let file_tokens: BTreeMap<String, BTreeSet<String>> =
        texts.iter().map(|(k, v)| (k.clone(), tokens(v))).collect();
    let mut ledgered: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut sources: BTreeMap<String, Option<String>> = BTreeMap::new();
    let (mut n_token, mut n_claim, mut n_forbid, mut n_count, mut n_context, mut n_name, mut n_order, mut n_heading, mut n_prose, mut n_proseorder, mut n_prosepos) = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    let file_sequences: BTreeMap<String, Vec<String>> = texts.iter().map(|(k,v)| (k.clone(), context_sequence(v))).collect();
    let mut ordered: BTreeMap<String, BTreeMap<usize, String>> = BTreeMap::new();
    let file_headings: BTreeMap<String, Vec<String>> = texts.iter().map(|(k,v)| (k.clone(), heading_sequence(v))).collect();
    let mut headed: BTreeMap<String, BTreeMap<usize, String>> = BTreeMap::new();
    let file_contexts: BTreeMap<String, BTreeMap<String, usize>> = texts.iter().map(|(k,v)| (k.clone(), context_units(v))).collect();
    let file_names: BTreeMap<String, BTreeMap<String, usize>> = texts.iter().map(|(k,v)| (k.clone(), joined_names(v))).collect();
    let mut contexted: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut named: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let file_counts: BTreeMap<String, BTreeMap<String, usize>> = texts.iter().map(|(k,v)| (k.clone(), token_counts(v))).collect();
    let mut counted: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let file_prose: BTreeMap<String, BTreeMap<String, usize>> = texts.iter().map(|(k,v)| (k.clone(), prose_units(v))).collect();
    let mut prosed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let file_proseorder: BTreeMap<String, Vec<String>> = texts.iter().map(|(k,v)| (k.clone(), prose_sequence(v))).collect();
    let mut proseordered: BTreeMap<String, BTreeMap<usize, String>> = BTreeMap::new();
    let file_prosepos: BTreeMap<String, Vec<(usize, String)>> = texts.iter().map(|(k,v)| (k.clone(), prose_positions(v))).collect();
    let mut proseposed: BTreeMap<String, BTreeMap<usize, (usize, String)>> = BTreeMap::new();

    {
        let mut seen_rows = BTreeSet::new();
        for r in &rows {
            if !seen_rows.insert((r.kind.clone(), r.file.clone(), r.value.clone())) {
                errors.push(format!("BAD_LEDGER duplicate row {} {} {}", r.kind, r.file, r.value));
            }
            let known = texts.contains_key(&r.file) || (r.kind == "FORBID" && r.file == "*");
            if !known { errors.push(format!("BAD_LEDGER unknown file {} {}", r.kind, r.file)); }
            if r.value.is_empty() { errors.push(format!("BAD_LEDGER empty value {}", r.kind)); }
            if !valid_timestamp(&r.timestamp) { errors.push(format!("BAD_LEDGER timestamp {}", r.timestamp)); }
            if r.kind != "FORBID" && r.kind != "COUNT" && r.kind != "CONTEXT" && r.kind != "NAME" && r.kind != "ORDER" && r.kind != "HEADING" && r.kind != "PROSE" && r.kind != "PROSEORDER" && r.kind != "PROSEPOS" && r.source == "-" { errors.push(format!("BAD_LEDGER {} without source", r.kind)); }
            if r.source != "-" && r.needle.is_empty() { errors.push("BAD_LEDGER empty needle".to_string()); }
            if r.source != "-" && Path::new(&r.source).components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))) {
                errors.push(format!("BAD_LEDGER source escapes root {}", r.source));
            }
        }
    }
    for r in &rows {
        if r.timestamp.is_empty() || r.scope.is_empty() {
            errors.push(format!("BAD_LEDGER {} {} missing timestamp or scope", r.kind, r.value));
        }
        if r.source != "-" {
            let entry = sources
                .entry(r.source.clone())
                .or_insert_with(|| read_source(source_root, &r.source));
            match entry {
                None => errors.push(format!("SOURCE_UNREADABLE {}", r.source)),
                Some(s) => {
                    if !normalize(s).contains(&normalize(&r.needle)) {
                        errors.push(format!(
                            "SOURCE_NEEDLE_MISSING {} {} needle={}",
                            r.file, r.value, r.needle
                        ));
                    }
                }
            }
        }
        match r.kind.as_str() {
            "TOKEN" => {
                n_token += 1;
                ledgered.entry(r.file.clone()).or_default().insert(r.value.clone());
                if !file_tokens.get(&r.file).map_or(false, |t| t.contains(&r.value)) {
                    errors.push(format!("MISSING_TOKEN {} {}", r.file, r.value));
                }
            }
            "CLAIM" => {
                n_claim += 1;
                let ok = texts
                    .get(&r.file)
                    .map_or(false, |t| claim_stands(t, &r.value));
                if !ok {
                    errors.push(format!("MISSING_CLAIM {} {}", r.file, r.value));
                }
            }
            "FORBID" => {
                n_forbid += 1;
                let code = r.scope.split(':').next().unwrap_or("FORBIDDEN");
                for (id, t) in &texts {
                    if (r.file == "*" || &r.file == id)
                        && normalize(t).to_lowercase().contains(&normalize(&r.value).to_lowercase())
                    {
                        errors.push(format!("{code} {id} {}", r.value));
                    }
                }
            }
            "COUNT" => {
                n_count += 1;
                counted.entry(r.file.clone()).or_default().insert(r.value.clone());
                let want: Option<usize> = canonical_count(&r.scope);
                let got = file_counts.get(&r.file).and_then(|m| m.get(&r.value)).copied().unwrap_or(0);
                match want { Some(w) if w == got && w > 0 => {}, Some(w) => errors.push(format!("MULTIPLICITY {} {} want {} got {}", r.file, r.value, w, got)), None => errors.push(format!("BAD_LEDGER count scope {} {}", r.file, r.value)) }
            }
            "CONTEXT" | "NAME" => {
                let is_ctx = r.kind == "CONTEXT";
                if is_ctx { n_context += 1; contexted.entry(r.file.clone()).or_default().insert(r.value.clone()); }
                else { n_name += 1; named.entry(r.file.clone()).or_default().insert(r.value.clone()); }
                let table = if is_ctx { &file_contexts } else { &file_names };
                let got = table.get(&r.file).and_then(|m| m.get(&r.value)).copied().unwrap_or(0);
                match canonical_count(&r.scope) { Some(w) if w == got && w > 0 => {}, Some(w) => errors.push(format!("{}_MISMATCH {} {} want {} got {}", r.kind, r.file, r.value, w, got)), None => errors.push(format!("BAD_LEDGER {} scope {} {}", r.kind, r.file, r.value)) }
                if is_ctx && got > 0 {
                    if let Some(t) = texts.get(&r.file) { let (_, neg) = occurrences_unnegated(t, &r.value); if neg > 0 { errors.push(format!("NEGATED_CONTEXT {} {}", r.file, r.value)); } }
                }
            }
            "PROSE" => {
                n_prose += 1;
                prosed.entry(r.file.clone()).or_default().insert(r.value.clone());
                let got = file_prose.get(&r.file).and_then(|m| m.get(&r.value)).copied().unwrap_or(0);
                match canonical_count(&r.scope) { Some(w) if w == got && w > 0 => {}, Some(w) => errors.push(format!("PROSE_MISMATCH {} {} want {} got {}", r.file, r.value, w, got)), None => errors.push(format!("BAD_LEDGER PROSE scope {} {}", r.file, r.value)) }
            }
            "PROSEORDER" => {
                // 2026-12-17 second pass: value is "<canonical index>:<sig>
                // :: <exact unit>", one row per pinned-prose occurrence.
                // PROSE alone is a multiset, so reordering pinned units
                // inside a measured block passed; the sequence must match
                // whole, like ORDER beside CONTEXT.
                n_proseorder += 1;
                let parsed = r.value.split_once(':').and_then(|(i, u)| canonical_index(i).map(|i| (i, u.to_string())));
                match (parsed, canonical_count(&r.scope)) {
                    (Some((i, u)), Some(1)) if !u.is_empty() => {
                        if proseordered.entry(r.file.clone()).or_default().insert(i, u).is_some() {
                            errors.push(format!("BAD_LEDGER duplicate PROSEORDER index {} {}", r.file, i));
                        }
                    }
                    _ => errors.push(format!("BAD_LEDGER PROSEORDER row {} {}", r.file, r.value)),
                }
            }
            "PROSEPOS" => {
                // 2026-12-19 third pass: value is "<canonical prose
                // index>:<canonical anchor>:<sig> :: <exact unit>",
                // one row per pinned-prose occurrence, the index
                // being the occurrence's place in prose_sequence (the
                // PROSEORDER index) and the anchor the number of
                // numeric units before it in its block. PROSEORDER
                // alone let a pinned unit cross a numeric unit while
                // keeping its prose order; the anchored sequence must
                // match whole, like ORDER beside CONTEXT.
                n_prosepos += 1;
                let parsed = r.value.split_once(':').and_then(|(i, rest)| canonical_index(i).and_then(|i|
                    rest.split_once(':').and_then(|(a, u)| canonical_index(a).map(|a| (i, a, u.to_string())))));
                match (parsed, canonical_count(&r.scope)) {
                    (Some((i, a, u)), Some(1)) if !u.is_empty() => {
                        if proseposed.entry(r.file.clone()).or_default().insert(i, (a, u)).is_some() {
                            errors.push(format!("BAD_LEDGER duplicate PROSEPOS index {} {}", r.file, i));
                        }
                    }
                    _ => errors.push(format!("BAD_LEDGER PROSEPOS row {} {}", r.file, r.value)),
                }
            }
            "ORDER" => {
                // 2026-12-16: value is "<canonical index>:<exact numeric unit>",
                // one row per unit occurrence. CONTEXT alone is a multiset, so
                // reordering numeric units passed; the sequence must match whole.
                // Non-numeric prose and headings stay free by design.
                n_order += 1;
                let parsed = r.value.split_once(':').and_then(|(i, u)| canonical_index(i).map(|i| (i, u.to_string())));
                match (parsed, canonical_count(&r.scope)) {
                    (Some((i, u)), Some(1)) if !u.is_empty() => {
                        if ordered.entry(r.file.clone()).or_default().insert(i, u).is_some() {
                            errors.push(format!("BAD_LEDGER duplicate ORDER index {} {}", r.file, i));
                        }
                    }
                    _ => errors.push(format!("BAD_LEDGER ORDER row {} {}", r.file, r.value)),
                }
            }
            "HEADING" => {
                // Value is "<canonical index>:<canonical units-before>:<exact
                // heading>", one row per ATX or setext heading; the anchored sequence
                // must match whole, so omission cannot skip the guard on a
                // file that has headings.
                n_heading += 1;
                let parsed = r.value.split_once(':').and_then(|(i, rest)|
                    canonical_index(i).and_then(|i| rest.split_once(':')
                        .and_then(|(a, h)| canonical_index(a).filter(|_| !h.is_empty()).map(|_| (i, rest.to_string())))));
                match (parsed, canonical_count(&r.scope)) {
                    (Some((i, u)), Some(1)) => {
                        if headed.entry(r.file.clone()).or_default().insert(i, u).is_some() {
                            errors.push(format!("BAD_LEDGER duplicate HEADING index {} {}", r.file, i));
                        }
                    }
                    _ => errors.push(format!("BAD_LEDGER HEADING row {} {}", r.file, r.value)),
                }
            }
            _ => errors.push(format!("BAD_LEDGER kind {}", r.kind)),
        }
    }
    for (id, toks) in &file_tokens {
        for t in toks {
            if !ledgered.get(id).map_or(false, |l| l.contains(t)) {
                errors.push(format!("UNLEDGERED_TOKEN {id} {t}"));
            }
        }
    }
    for (id, toks) in &file_tokens { for t in toks { if !counted.get(id).map_or(false, |l| l.contains(t)) { errors.push(format!("MISSING_COUNT {id} {t}")); } } }
    for (id, m) in &file_contexts { for u in m.keys() { if !contexted.get(id).map_or(false, |l| l.contains(u)) { errors.push(format!("UNLEDGERED_CONTEXT {id} {u}")); } } }
    for (id, m) in &file_names { for u in m.keys() { if !named.get(id).map_or(false, |l| l.contains(u)) { errors.push(format!("UNLEDGERED_NAME {id} {u}")); } } }
    for (id, m) in &file_prose { for u in m.keys() { if !prosed.get(id).map_or(false, |l| l.contains(u)) { errors.push(format!("UNLEDGERED_PROSE {id} {u}")); } } }
    for (id, seq) in &file_sequences {
        let got = ordered.get(id);
        for (i, u) in seq.iter().enumerate() {
            match got.and_then(|m| m.get(&i)) {
                Some(w) if w == u => {}
                Some(w) => errors.push(format!("ORDER_MISMATCH {id} {i} want {w} got {u}")),
                None => errors.push(format!("MISSING_ORDER {id} {i} {u}")),
            }
        }
        if let Some(m) = got { for (i, u) in m { if *i >= seq.len() { errors.push(format!("ORDER_EXTRA {id} {i} {u}")); } } }
    }
    for (id, seq) in &file_headings {
        let got = headed.get(id);
        for (i, u) in seq.iter().enumerate() {
            match got.and_then(|m| m.get(&i)) {
                Some(w) if w == u => {}
                Some(w) => errors.push(format!("HEADING_MISMATCH {id} {i} want {w} got {u}")),
                None => errors.push(format!("MISSING_HEADING {id} {i} {u}")),
            }
        }
        if let Some(m) = got { for (i, u) in m { if *i >= seq.len() { errors.push(format!("HEADING_EXTRA {id} {i} {u}")); } } }
    }
    for (id, seq) in &file_proseorder {
        let got = proseordered.get(id);
        for (i, u) in seq.iter().enumerate() {
            match got.and_then(|m| m.get(&i)) {
                Some(w) if w == u => {}
                Some(w) => errors.push(format!("PROSEORDER_MISMATCH {id} {i} want {w} got {u}")),
                None => errors.push(format!("MISSING_PROSEORDER {id} {i} {u}")),
            }
        }
        if let Some(m) = got { for (i, u) in m { if *i >= seq.len() { errors.push(format!("PROSEORDER_EXTRA {id} {i} {u}")); } } }
    }
    for (id, seq) in &file_prosepos {
        let got = proseposed.get(id);
        for (i, (a, u)) in seq.iter().enumerate() {
            match got.and_then(|m| m.get(&i)) {
                Some((wa, wu)) if wa == a && wu == u => {}
                Some((wa, wu)) => errors.push(format!("PROSEPOS_MISMATCH {id} {i} want {wa}:{wu} got {a}:{u}")),
                None => errors.push(format!("MISSING_PROSEPOS {id} {i} {a}:{u}")),
            }
        }
        if let Some(m) = got { for (i, (a, u)) in m { if *i >= seq.len() { errors.push(format!("PROSEPOS_EXTRA {id} {i} {a}:{u}")); } } }
    }
    errors.sort();
    errors.dedup();
    if errors.is_empty() {
        (
            true,
            format!(
                "PASS files={} token_rows={} claim_rows={} forbid_rows={} count_rows={} context_rows={} name_rows={} order_rows={} heading_rows={} prose_rows={} proseorder_rows={} prosepos_rows={} tokens_census={} tokens_readings={} tokens_homelab={}\n",
                texts.len(),
                n_token,
                n_claim,
                n_forbid,
                n_count,
                n_context,
                n_name,
                n_order,
                n_heading,
                n_prose,
                n_proseorder,
                n_prosepos,
                file_tokens["census"].len(),
                file_tokens["readings"].len(),
                file_tokens["homelab"].len()
            ),
        )
    } else {
        (false, format!("REFUSED\n{}\n", errors.join("\n")))
    }
}

fn copy_refs(from: &Path, to: &Path) {
    for (_, rel) in files() {
        let dst = to.join(rel);
        fs::create_dir_all(dst.parent().unwrap()).unwrap();
        fs::copy(from.join(rel), &dst).unwrap();
    }
}

fn mutate(dir: &Path, rel: &str, old: &str, new: &str) {
    let p = dir.join(rel);
    let t = fs::read_to_string(&p).unwrap();
    assert!(t.contains(old), "plant target missing: {old}");
    fs::write(&p, t.replacen(old, new, 1)).unwrap();
}

fn self_test(refs: &Path, ledger: &Path, source_root: &Path, work: &Path) -> bool {
    let mut ok = true;
    let mut report = |name: &str, good: bool, detail: &str| {
        println!("{} {name} {}", if good { "ok" } else { "FAIL" }, detail.trim());
        if !good {
            ok = false;
        }
    };
    let clean = work.join("clean");
    copy_refs(refs, &clean);
    let (p1, o1) = validate(&clean, ledger, source_root);
    let (p2, o2) = validate(&clean, ledger, source_root);
    report("clean-pass", p1, &o1);
    report("second-run-exact", p2 && o1 == o2, "byte-identical output");

    let cases: Vec<(&str, &str, &str, &str, &str)> = vec![
        (
            "stale-number",
            "census-cost-follows-entries.md",
            "35.674",
            "35.667",
            "UNLEDGERED_TOKEN census 35.667",
        ),
        (
            "over-scoped",
            "homelab-2026-12-12/homelab-readings-reference.md",
            "Licence: MIT. Agent Embassy.",
            "This holds on all Linux machines. Licence: MIT. Agent Embassy.",
            "OVERSCOPE homelab",
        ),
        (
            "invented-traction",
            "five-readings-that-lie.md",
            "Licence: MIT. Agent Embassy.",
            "It has 500 downloads. Licence: MIT. Agent Embassy.",
            "TRACTION readings",
        ),
        (
            "swapped-numbers",
            "census-cost-follows-entries.md",
            "| A first | 262 | 1,924,995 | 35.674 |",
            "| A first | 262 | 1,924,995 | 20.884 |",
            "MISSING_CLAIM census",
        ),
        (
            "partial-limit-dropped",
            "census-cost-follows-entries.md",
            "so it is not that home directory's full entry count",
            "so it is the count recorded that day",
            "MISSING_CLAIM census",
        ),
    ];
    for (name, rel, old, new, expect) in cases {
        let dir = work.join(name);
        copy_refs(refs, &dir);
        mutate(&dir, rel, old, new);
        let (passed, out) = validate(&dir, ledger, source_root);
        let first = out.lines().nth(1).unwrap_or("").to_string();
        report(name, !passed && out.contains(expect), &format!("refused; {first}"));
    }
    ok
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let p = |i: usize| PathBuf::from(&a[i]);
    match a.get(1).map(|s| s.as_str()) {
        Some("check") if a.len() == 5 => {
            let (ok, out) = validate(&p(2), &p(3), &p(4));
            print!("{out}");
            exit(if ok { 0 } else { 3 });
        }
        Some("self-test") if a.len() == 6 => {
            exit(if self_test(&p(2), &p(3), &p(4), &p(5)) { 0 } else { 3 });
        }
        Some("counts") if a.len() == 3 => {
            for (id, rel) in files() { let t = fs::read_to_string(p(2).join(rel)).unwrap(); for (tok, n) in token_counts(&t) { println!("COUNT\t{id}\t{tok}\t-\t2026-12-15\tcount={n}\t-"); } }
        }
        Some("contexts") if a.len() == 3 => {
            for (id, rel) in files() { let t = fs::read_to_string(p(2).join(rel)).unwrap();
                for (u, n) in context_units(&t) { println!("CONTEXT\t{id}\t{u}\t-\t2026-12-15\tcount={n}\t-"); }
                for (u, n) in joined_names(&t) { println!("NAME\t{id}\t{u}\t-\t2026-12-15\tcount={n}\t-"); }
                for (i, u) in context_sequence(&t).iter().enumerate() { println!("ORDER\t{id}\t{i}:{u}\t-\t2026-12-16\tcount=1\t-"); }
                for (i, u) in heading_sequence(&t).iter().enumerate() { println!("HEADING\t{id}\t{i}:{u}\t-\t2026-12-16\tcount=1\t-"); }
                for (u, n) in prose_units(&t) { println!("PROSE\t{id}\t{u}\t-\t2026-12-17\tcount={n}\t-"); }
                for (i, u) in prose_sequence(&t).iter().enumerate() { println!("PROSEORDER\t{id}\t{i}:{u}\t-\t2026-12-17\tcount=1\t-"); }
                for (i, (a, u)) in prose_positions(&t).iter().enumerate() { println!("PROSEPOS\t{id}\t{i}:{a}:{u}\t-\t2026-12-19\tcount=1\t-"); } }
        }
        _ => {
            eprintln!("usage: claim-validator check <refs> <ledger> <source-root>");
            eprintln!("       claim-validator self-test <refs> <ledger> <source-root> <work>");
            exit(2);
        }
    }
}

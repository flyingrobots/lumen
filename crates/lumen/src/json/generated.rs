//! Generated evidence for the reader's "for all" claims (testing standard rules 5 and 11).
//!
//! Oracles: number tokens are built from the grammar of RFC 8259, section 6, so each is valid,
//! and malformed ones break one rule of it, so each is invalid, by construction. Documents are
//! value trees written by [`write`], a writer local to this file that shares no code with the
//! reader and chooses its white space and escapes at random; reading one back must give the tree
//! it was written from. A position is checked against the standard library's UTF-8 decoder. Every
//! failure names the test's seed and the case seed; replay a case with `Gen::new(case_seed)`.

use std::collections::BTreeSet;

use super::*;
use crate::generator::Gen;

const SEED: u64 = 0x5EED_0000_0211;

fn parse(bytes: &[u8]) -> Result<JsonValue, JsonError> {
    parse_json(bytes, JsonLimits::default())
}

fn chance(rng: &mut Gen, one_in: u64) -> bool {
    rng.below(one_in) == 0
}

fn pick<T: Copy>(rng: &mut Gen, items: &[T]) -> T {
    items[usize::try_from(rng.below(items.len() as u64)).expect("a small index")]
}

/// At least `min` decimal digits, any of them: up to 6, or one time in eight up to 400.
fn digits(rng: &mut Gen, min: u64) -> String {
    let max = if chance(rng, 8) { 400 } else { 6 };
    (0..rng.between(min, max)).map(|_| char::from(pick(rng, b"0123456789"))).collect()
}

/// The integer part: `0`, or a digit 1 to 9 and more digits.
fn int_part(rng: &mut Gen) -> String {
    if chance(rng, 3) {
        "0".to_owned()
    } else {
        format!("{}{}", char::from(pick(rng, b"123456789")), digits(rng, 0))
    }
}

/// `e` or `E`, an optional sign and at least one digit (leading zeros allowed).
fn exponent(rng: &mut Gen) -> String {
    format!("{}{}{}", pick(rng, &["e", "E"]), pick(rng, &["", "+", "-"]), digits(rng, 1))
}

/// A valid number token: `-? int frac? exp?`.
fn number_token(rng: &mut Gen) -> String {
    let sign = if chance(rng, 2) { "-" } else { "" };
    let frac = if chance(rng, 2) { format!(".{}", digits(rng, 1)) } else { String::new() };
    let exp = if chance(rng, 2) { exponent(rng) } else { String::new() };
    format!("{sign}{}{frac}{exp}", int_part(rng))
}

/// A token that breaks one rule of the grammar, and the rule.
fn malformed_token(rng: &mut Gen) -> (String, &'static str) {
    let sign = if chance(rng, 2) { "-" } else { "" };
    let int = int_part(rng);
    let frac = format!(".{}", digits(rng, 1));
    match rng.below(9) {
        0 => (format!("{sign}0{}", digits(rng, 1)), "a leading zero"),
        1 => (format!("{sign}{frac}"), "no integer part"),
        2 => (
            format!("{sign}{int}.{}", if chance(rng, 2) { exponent(rng) } else { String::new() }),
            "a point with no digit after it",
        ),
        3 => (
            format!("{sign}{int}{}{}", pick(rng, &["e", "E"]), pick(rng, &["", "+", "-"])),
            "an exponent with no digit",
        ),
        4 => (format!("+{int}"), "a plus sign before the number"),
        5 => (format!("{sign}{int}{frac}{frac}"), "two fractions"),
        6 => (format!("{sign}0x{}", pick(rng, &["1", "ff", "A0"])), "hexadecimal"),
        7 => (format!("{}{int}", pick(rng, &["--", "-+", "+-"])), "two signs"),
        _ => (
            pick(rng, &["-", "Infinity", "-Infinity", "NaN", "1_000", "\u{ff11}"]).to_owned(),
            "not a number",
        ),
    }
}

/// White space between tokens: none, or a few of the four kinds.
fn space(rng: &mut Gen) -> String {
    if chance(rng, 2) {
        return String::new();
    }
    (0..rng.between(1, 3)).map(|_| pick(rng, &[' ', '\t', '\n', '\r'])).collect()
}

/// Characters a string may hold: ASCII, the ones that must be escaped, and several byte lengths.
const CHARS: &[char] = &[
    'a',
    'Z',
    '0',
    ' ',
    '/',
    '"',
    '\\',
    '\n',
    '\t',
    '\r',
    '\u{0}',
    '\u{8}',
    '\u{c}',
    '\u{1f}',
    '\u{7f}',
    '\u{e9}',
    '\u{3c0}',
    '\u{2028}',
    '\u{fffd}',
    '\u{ffff}',
    '\u{1f600}',
    '\u{10ffff}',
];

fn text(rng: &mut Gen) -> String {
    (0..rng.below(6)).map(|_| pick(rng, CHARS)).collect()
}

/// A tree of at most `depth` more levels.
fn tree(rng: &mut Gen, depth: u32) -> JsonValue {
    match rng.below(if depth == 0 { 4 } else { 6 }) {
        0 => match pick(rng, &[None, Some(true), Some(false)]) {
            None => JsonValue::Null,
            Some(b) => JsonValue::Bool(b),
        },
        1 => JsonValue::Number(number_token(rng)),
        2 | 3 => JsonValue::String(text(rng)),
        4 => JsonValue::Array((0..rng.below(4)).map(|_| tree(rng, depth - 1)).collect()),
        _ => {
            let mut keys = BTreeSet::new();
            let mut members = Vec::new();
            for _ in 0..rng.below(4) {
                let key = text(rng);
                if keys.insert(key.clone()) {
                    members.push((key, tree(rng, depth - 1)));
                }
            }
            JsonValue::Object(members)
        }
    }
}

/// A top-level array or object, so that no proper prefix of its text is a document.
fn container(rng: &mut Gen) -> JsonValue {
    loop {
        let value = tree(rng, 4);
        if matches!(value, JsonValue::Array(_) | JsonValue::Object(_)) {
            return value;
        }
    }
}

/// One character of a string, escaped where it must be and at random where it may be.
fn write_char(out: &mut String, c: char, rng: &mut Gen) {
    let short = match c {
        '"' => Some("\\\""),
        '\\' => Some("\\\\"),
        '\n' => Some("\\n"),
        '\t' => Some("\\t"),
        '\r' => Some("\\r"),
        '\u{8}' => Some("\\b"),
        '\u{c}' => Some("\\f"),
        '/' if chance(rng, 2) => Some("\\/"),
        _ => None,
    };
    let must = c < ' ' || c == '"' || c == '\\';
    match short {
        Some(escape) if chance(rng, 4) || !must => out.push_str(escape),
        _ if must || chance(rng, 4) => {
            let mut units = [0u16; 2];
            for unit in c.encode_utf16(&mut units) {
                let hex = format!("{unit:04x}");
                out.push_str("\\u");
                out.push_str(&if chance(rng, 2) { hex.to_uppercase() } else { hex });
            }
        }
        _ => out.push(c),
    }
}

fn write_string(out: &mut String, text: &str, rng: &mut Gen) {
    out.push('"');
    for c in text.chars() {
        write_char(out, c, rng);
    }
    out.push('"');
}

/// The text of `value`, with random white space between its tokens and random escapes.
fn write(out: &mut String, value: &JsonValue, rng: &mut Gen) {
    match value {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonValue::Number(token) => out.push_str(token),
        JsonValue::String(text) => write_string(out, text, rng),
        JsonValue::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                out.push_str(if i == 0 { "" } else { "," });
                out.push_str(&space(rng));
                write(out, item, rng);
                out.push_str(&space(rng));
            }
            out.push_str(&space(rng));
            out.push(']');
        }
        JsonValue::Object(members) => {
            out.push('{');
            for (i, (key, item)) in members.iter().enumerate() {
                out.push_str(if i == 0 { "" } else { "," });
                out.push_str(&space(rng));
                write_string(out, key, rng);
                out.push_str(&space(rng));
                out.push(':');
                out.push_str(&space(rng));
                write(out, item, rng);
                out.push_str(&space(rng));
            }
            out.push_str(&space(rng));
            out.push('}');
        }
    }
}

fn written(value: &JsonValue, rng: &mut Gen) -> String {
    let mut out = space(rng);
    write(&mut out, value, rng);
    out.push_str(&space(rng));
    out
}

/// For all valid number tokens, bare or in a container: the value is the token, byte for byte.
/// 2 000 cases, about one in eight with digit runs of up to 400; well under a second.
#[test]
fn a_generated_number_token_is_returned_exactly_as_written() {
    for case in 0..2_000 {
        let case_seed = Gen::case_seed(SEED, case);
        let rng = &mut Gen::new(case_seed);
        let token = number_token(rng);
        let context = rng.below(3);
        let (before, after) = (space(rng), space(rng));
        let doc = match context {
            0 => format!("{before}{token}{after}"),
            1 => format!("[{before}{token}{after}]"),
            _ => format!("{{\"n\":{before}{token}{after}}}"),
        };
        let value = parse(doc.as_bytes())
            .unwrap_or_else(|e| panic!("seed {SEED:#x} case seed {case_seed:#x}: {doc:?}: {e}"));
        let number = match context {
            0 => Some(&value),
            1 => value.as_array().and_then(<[_]>::first),
            _ => value.get("n"),
        };
        assert_eq!(
            number.and_then(JsonValue::as_number),
            Some(token.as_str()),
            "seed {SEED:#x} case seed {case_seed:#x}: {doc:?}"
        );
    }
}

/// For all tokens that break one rule of the grammar, bare or in an array: refused, at a
/// position inside the document. 2 000 cases over nine kinds of break.
#[test]
fn a_generated_malformed_number_is_refused() {
    for case in 0..2_000 {
        let case_seed = Gen::case_seed(SEED ^ 1, case);
        let rng = &mut Gen::new(case_seed);
        let (token, rule) = malformed_token(rng);
        for doc in [token.clone(), format!("[{token}]")] {
            match parse(doc.as_bytes()) {
                Ok(value) => panic!(
                    "seed {SEED:#x} case seed {case_seed:#x}: {doc:?} ({rule}) read as {value:?}"
                ),
                Err(error) => assert!(error.offset() <= doc.len(), "{doc:?}: {error}"),
            }
        }
    }
}

/// For all generated trees: written with random white space and escapes, the text reads back
/// as the same tree (`read(write(x)) == x`). 1 000 trees of up to 5 levels; under a second.
#[test]
fn a_generated_document_reads_back_as_the_tree_it_was_written_from() {
    for case in 0..1_000 {
        let case_seed = Gen::case_seed(SEED ^ 2, case);
        let rng = &mut Gen::new(case_seed);
        let value = tree(rng, 4);
        let doc = written(&value, rng);
        let read = parse(doc.as_bytes())
            .unwrap_or_else(|e| panic!("seed {SEED:#x} case seed {case_seed:#x}: {doc:?}: {e}"));
        assert_eq!(read, value, "seed {SEED:#x} case seed {case_seed:#x}: {doc:?}");
    }
}

/// Line and column of byte `offset`, by the standard library's decoder: the prefix must be
/// UTF-8, the line is one more than its line feeds, the column one more than the characters
/// after the last line feed.
fn position_by_std(doc: &[u8], offset: usize) -> Option<(usize, usize)> {
    let before = core::str::from_utf8(doc.get(..offset)?).ok()?;
    let line = before.split('\n').count();
    let column = before.split('\n').next_back().map_or(0, |last| last.chars().count()) + 1;
    Some((line, column))
}

/// For all generated documents whose top level is a container, every proper prefix (every
/// byte, including inside a multi-byte character) is refused, with an offset no further than
/// the cut and the line and column the standard library's decoder gives for that offset.
/// 150 documents, about 25 000 prefixes; about a second in the test profile.
#[test]
fn every_truncation_of_a_generated_document_is_refused_at_a_position_within_it() {
    let mut prefixes = 0;
    for case in 0..150 {
        let case_seed = Gen::case_seed(SEED ^ 3, case);
        let rng = &mut Gen::new(case_seed);
        let doc = written(&container(rng), rng).trim_end().to_owned();
        let bytes = doc.as_bytes();
        for cut in 0..bytes.len() {
            let at = format!("seed {SEED:#x} case seed {case_seed:#x} cut {cut}: {doc:?}");
            let error = parse(&bytes[..cut]).expect_err(&at);
            assert!(error.offset() <= cut, "{at}: {error}");
            let expected = position_by_std(bytes, error.offset());
            assert_eq!(Some((error.line(), error.column())), expected, "{at}: {error}");
            prefixes += 1;
        }
    }
    assert!(prefixes > 10_000, "only {prefixes} prefixes");
}

/// Bytes worth inserting: the grammar's own, white space, and bytes that are not UTF-8.
const NOISE: &[u8] =
    b"[]{}\",:-+.0123456789eEtrufalsn\\ \t\r\n\x00\x1f\x7f\x80\xbf\xc3\xe9\xed\xf0\xff";

/// For all documents made by mutating generated ones (and random strings of grammar bytes): the
/// reader returns, never panics; a refusal is at a position inside the input; and an accepted
/// one is a fixpoint, reading back as itself once written again. 4 000 inputs; about a second.
#[test]
fn a_mutated_document_is_read_or_refused_at_a_position_never_a_panic() {
    let mut accepted = 0;
    for case in 0..4_000 {
        let case_seed = Gen::case_seed(SEED ^ 4, case);
        let rng = &mut Gen::new(case_seed);
        let mut bytes = if chance(rng, 5) {
            (0..rng.below(40)).map(|_| pick(rng, NOISE)).collect()
        } else {
            written(&tree(rng, 4), rng).into_bytes()
        };
        for _ in 0..rng.between(1, 4) {
            let at = usize::try_from(rng.below(bytes.len() as u64 + 1)).expect("small");
            match rng.below(3) {
                0 => bytes.insert(at, pick(rng, NOISE)),
                1 if at < bytes.len() => {
                    bytes.remove(at);
                }
                _ if at < bytes.len() => bytes[at] = pick(rng, NOISE),
                _ => bytes.push(pick(rng, NOISE)),
            }
        }
        let at = format!(
            "seed {SEED:#x} case seed {case_seed:#x}: {:?}",
            String::from_utf8_lossy(&bytes)
        );
        match parse(&bytes) {
            Ok(value) => {
                accepted += 1;
                let again = written(&value, rng);
                assert_eq!(parse(again.as_bytes()).as_ref(), Ok(&value), "{at}");
            }
            Err(error) => {
                assert!(error.offset() <= bytes.len(), "{at}: {error}");
                assert!(error.line() >= 1 && error.column() >= 1, "{at}: {error}");
            }
        }
    }
    // Witness: some mutations leave a valid document, so the fixpoint branch is exercised.
    assert!(accepted > 100, "only {accepted} mutated documents were accepted");
}

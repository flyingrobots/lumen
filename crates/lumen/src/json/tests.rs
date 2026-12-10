//! Unit tests of the reader: limits exactly on and one past, every truncation, positions.
//!
//! Oracles: the limits and positions are written by hand from the contract in the module
//! documentation, never computed by the reader. Truncation uses documents whose validity is
//! known by construction: a proper prefix of a document whose top level is a container or a
//! string is never valid JSON, since the closing bracket or quote is the last byte.

use super::*;

fn parse(text: &[u8]) -> Result<JsonValue, JsonError> {
    parse_json(text, JsonLimits::default())
}

fn nested(depth: usize) -> Vec<u8> {
    let mut doc = vec![b'['; depth];
    doc.extend(vec![b']'; depth]);
    doc
}

#[test]
fn the_reader_has_an_identity() {
    assert_eq!(JSON_READER_ID, "lumen-json-reader/1");
}

#[test]
fn nesting_exactly_at_the_depth_limit_is_read() {
    let limits = JsonLimits::new(5, 1000).unwrap();
    assert!(parse_json(&nested(5), limits).is_ok());
}

#[test]
fn nesting_one_past_the_depth_limit_is_refused_at_the_bracket() {
    let limits = JsonLimits::new(5, 1000).unwrap();
    let error = parse_json(&nested(6), limits).unwrap_err();
    assert_eq!(error.kind(), &JsonErrorKind::TooDeep { limit: 5 });
    assert_eq!((error.offset(), error.line(), error.column()), (5, 1, 6));
}

#[test]
fn objects_count_toward_depth_like_arrays() {
    let limits = JsonLimits::new(2, 1000).unwrap();
    assert!(parse_json(br#"{"a":{}}"#, limits).is_ok());
    let error = parse_json(br#"{"a":{"b":{}}}"#, limits).unwrap_err();
    assert_eq!(error.kind(), &JsonErrorKind::TooDeep { limit: 2 });
    // Oracle, by hand: `{`0 `"a"`1-3 `:`4 `{`5 `"b"`6-8 `:`9 and the third container's `{` is 10.
    assert_eq!(error.offset(), 10);
}

#[test]
fn depth_zero_admits_scalars_only() {
    let limits = JsonLimits::new(0, 1000).unwrap();
    assert!(parse_json(b"1", limits).is_ok());
    assert_eq!(parse_json(b"[]", limits).unwrap_err().offset(), 0);
}

#[test]
fn too_deep_is_refused_before_the_rest_is_read() {
    // Unterminated and past the limit: the depth error comes first, so nothing deeper was stored.
    let limits = JsonLimits::new(3, 1000).unwrap();
    let error = parse_json(b"[[[[[[[[", limits).unwrap_err();
    assert_eq!(error.kind(), &JsonErrorKind::TooDeep { limit: 3 });
}

#[test]
fn the_depth_ceiling_is_accepted_and_one_past_it_is_refused() {
    assert!(JsonLimits::new(JSON_MAX_DEPTH_CEILING, 1).is_ok());
    let error = JsonLimits::new(JSON_MAX_DEPTH_CEILING + 1, 1).unwrap_err();
    assert_eq!(error.max_depth(), 1025);
}

#[test]
fn a_document_at_the_ceiling_is_read_and_dropped_on_a_test_thread() {
    let limits = JsonLimits::new(JSON_MAX_DEPTH_CEILING, 1 << 20).unwrap();
    let value = parse_json(&nested(JSON_MAX_DEPTH_CEILING), limits).unwrap();
    assert_eq!(value.clone(), value);
}

#[test]
fn input_exactly_at_the_size_limit_is_read() {
    let limits = JsonLimits::new(4, 7).unwrap();
    assert!(parse_json(b"[1,2,3]", limits).is_ok());
}

#[test]
fn input_one_byte_past_the_size_limit_is_refused_before_being_read() {
    let limits = JsonLimits::new(4, 7).unwrap();
    // Invalid after byte 7 as well, but the size is what is reported, at the start of the input.
    let error = parse_json(b"[1,2,3]]", limits).unwrap_err();
    assert_eq!(error.kind(), &JsonErrorKind::TooLarge { length: 8, limit: 7 });
    assert_eq!((error.offset(), error.line(), error.column()), (0, 1, 1));
}

#[test]
fn a_too_large_input_is_refused_at_its_start_whatever_its_bytes() {
    // Oracle: the contract of `TooLarge`, whose position is offset 0, line 1, column 1 for any
    // input; neither line feeds nor bytes that are not UTF-8 within the limit move it.
    let limits = JsonLimits::new(4, 3).unwrap();
    for doc in [&b"\xff\xff\xff\xff\xff"[..], b"\n\n\n\n", b"\"\xc3\xa9\xc3\xa9\""] {
        let error = parse_json(doc, limits).unwrap_err();
        let length = doc.len();
        assert_eq!(error.kind(), &JsonErrorKind::TooLarge { length, limit: 3 }, "{doc:?}");
        assert_eq!((error.offset(), error.line(), error.column()), (0, 1, 1), "{doc:?}");
    }
}

#[test]
fn a_zero_byte_limit_still_reports_empty_input_as_an_end() {
    let limits = JsonLimits::new(4, 0).unwrap();
    let error = parse_json(b"", limits).unwrap_err();
    assert!(matches!(error.kind(), JsonErrorKind::UnexpectedEnd { .. }));
    assert!(matches!(parse_json(b"1", limits).unwrap_err().kind(), JsonErrorKind::TooLarge { .. }));
}

#[test]
fn the_defaults_are_the_stated_values() {
    let d = JsonLimits::default();
    assert_eq!((d.max_depth(), d.max_bytes()), (128, 16_777_216));
}

const DOCUMENTS: &[&str] = &[
    r#"{"a":[1,-2.5e+3,true,false,null,"xé😀\n"],"b":{"c":{}},"d":[]}"#,
    "[\n  {\"k\": \"v\"},\n  [[], [[]]],\n  0\n]",
    r#""a string with \"escapes\" and \\ and é and 😀""#,
    r#"{"é😀":"\/","":[0,-0,0.0,1E400]}"#,
];

#[test]
fn every_proper_prefix_of_a_container_or_string_document_is_refused_with_a_position() {
    for doc in DOCUMENTS {
        let bytes = doc.as_bytes();
        assert!(parse(bytes).is_ok(), "{doc}");
        for cut in 0..bytes.len() {
            let error = parse(&bytes[..cut]).expect_err(&format!("{doc} cut at {cut}"));
            assert!(error.line() >= 1 && error.column() >= 1);
            assert!(error.offset() <= cut, "{doc} cut at {cut}: {error}");
        }
    }
}

#[test]
fn every_truncation_of_a_scalar_document_is_refused_or_is_itself_valid() {
    // Oracle: the valid prefixes of `-12.5e+3` are those that end in a digit and are complete
    // numbers: `-1`, `-12`, `-12.5` and `-12.5e+3`; the others must be refused.
    let doc = b"-12.5e+3";
    let valid = [2usize, 3, 5, 8];
    for cut in 1..=doc.len() {
        assert_eq!(parse(&doc[..cut]).is_ok(), valid.contains(&cut), "cut at {cut}");
    }
}

#[test]
fn positions_count_characters_in_columns_and_line_feeds_in_lines() {
    // Oracle, by hand: line 1 is `["",` and its line feed, bytes 0 to 4. Line 2 is `"é😀" x]`:
    // `"`5, `é` 6-7, `😀` 8-11, `"`12, a space 13 and the stray `x` at byte 14. Five characters
    // come before it on its line, so it is column 6.
    let error = parse("[\"\",\n\"é😀\" x]".as_bytes()).unwrap_err();
    assert_eq!((error.line(), error.column()), (2, 6));
    assert_eq!(error.offset(), 14);
}

#[test]
fn a_carriage_return_is_a_character_of_its_line() {
    let error = parse(b"[1,\r\n2 3]").unwrap_err();
    assert_eq!((error.line(), error.column()), (2, 3));
    // Oracle, by hand: `[`, `1`, `,`, the carriage return, `2` and a space come before the stray
    // `3`: six characters on line 1, so it is column 7.
    let error = parse(b"[1,\r2 3]").unwrap_err();
    assert_eq!((error.line(), error.column()), (1, 7));
}

#[test]
fn an_error_at_the_end_is_at_the_length() {
    let error = parse(b"[1,\n").unwrap_err();
    assert_eq!((error.offset(), error.line(), error.column()), (4, 2, 1));
}

#[test]
fn display_names_line_and_column() {
    let text = parse(b"[1,]").unwrap_err().to_string();
    assert!(text.starts_with("line 1, column 4: "), "{text}");
}

#[test]
fn accessors_read_the_tree() {
    let v = parse(br#"{"a":[1],"s":"t","n":2.50}"#).unwrap();
    assert_eq!(v.get("a").and_then(JsonValue::as_array).map(<[_]>::len), Some(1));
    assert_eq!(v.get("s").and_then(JsonValue::as_str), Some("t"));
    assert_eq!(v.get("n").and_then(JsonValue::as_number), Some("2.50"));
    assert_eq!(v.as_object().map(<[_]>::len), Some(3));
    assert_eq!(v.get("zz"), None);
    assert_eq!(JsonValue::Null.get("a"), None);
}

#[test]
fn members_keep_document_order() {
    let v = parse(br#"{"b":1,"a":2,"c":3}"#).unwrap();
    let keys: Vec<&str> = v.as_object().unwrap().iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["b", "a", "c"]);
}

#[test]
fn the_size_limit_is_checked_before_the_first_byte_is_read() {
    // Invalid at byte 0 and one byte too long: the size is reported, so nothing was read.
    let limits = JsonLimits::new(4, 3).unwrap();
    let error = parse_json(b"xxxx", limits).unwrap_err();
    assert_eq!(error.kind(), &JsonErrorKind::TooLarge { length: 4, limit: 3 });
}

#[test]
fn a_document_far_past_the_depth_limit_is_refused_at_the_first_bracket_past_it() {
    // Oracle, by hand: 100 000 opening brackets and the default limit of 128; the 129th bracket
    // is byte 128, column 129, and nothing after it is read (the input ends unclosed).
    let error = parse(&vec![b'['; 100_000]).unwrap_err();
    assert_eq!(error.kind(), &JsonErrorKind::TooDeep { limit: 128 });
    assert_eq!((error.offset(), error.line(), error.column()), (128, 1, 129));
}

#[test]
fn depth_counts_open_containers_not_siblings() {
    let limits = JsonLimits::new(2, 1000).unwrap();
    // Oracle, by hand: the outer array is level 1 and each element level 2; four siblings at
    // level 2 are still two levels.
    assert!(parse_json(br#"[[1],[2],{"a":1},[]]"#, limits).is_ok());
}

#[test]
fn number_tokens_are_kept_as_written() {
    // Oracle: the source text. None of these is the same token after a round trip through a
    // float: `-0` and `1.50` lose their form, `1E400` overflows, and 30 digits lose precision.
    let v = parse(b"[-0, 1.50, 1E400, 123456789012345678901234567890, 0e-0]").unwrap();
    let tokens: Vec<&str> = v.as_array().unwrap().iter().filter_map(JsonValue::as_number).collect();
    assert_eq!(tokens, ["-0", "1.50", "1E400", "123456789012345678901234567890", "0e-0"]);
}

#[test]
fn a_malformed_number_is_refused_at_the_byte_that_breaks_the_grammar() {
    // Oracle, by hand from RFC 8259 section 6: the first byte the grammar cannot take.
    for (doc, offset) in [("[01]", 2), ("[1.]", 3), ("[1e+]", 4), ("[-]", 2), ("[.5]", 1)] {
        let error = parse(doc.as_bytes()).unwrap_err();
        assert!(matches!(error.kind(), JsonErrorKind::UnexpectedByte { .. }), "{doc}: {error}");
        assert_eq!(error.offset(), offset, "{doc}: {error}");
    }
}

#[test]
fn every_control_byte_unescaped_in_a_string_is_refused_and_a_space_is_not() {
    // Oracle: RFC 8259 section 7, `unescaped = %x20-21 / %x23-5B / %x5D-10FFFF`, so each byte
    // 0x00 to 0x1F must be escaped and 0x20 need not be. The document is `"`, the byte and `"`;
    // the byte is offset 1, line 1, column 2 (a line feed ends its line only after it).
    for byte in 0x00..=0x1F_u8 {
        let error = parse(&[b'"', byte, b'"']).expect_err(&format!("byte 0x{byte:02X} accepted"));
        assert_eq!(error.kind(), &JsonErrorKind::ControlCharacter { byte }, "byte 0x{byte:02X}");
        let position = (error.offset(), error.line(), error.column());
        assert_eq!(position, (1, 1, 2), "byte 0x{byte:02X}");
    }
    assert_eq!(parse(b"\" \""), Ok(JsonValue::String(" ".to_owned())));
}

#[test]
fn a_duplicate_key_is_refused_at_its_opening_quote() {
    let error = parse(br#"{"a":1, "a":2}"#).unwrap_err();
    assert_eq!(error.kind(), &JsonErrorKind::DuplicateKey { key: "a".to_owned() });
    assert_eq!(error.offset(), 8);
}

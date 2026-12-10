//! Size class: small (in process, one thread, no file, no network).
//!
//! The checks every test of the command's output relies on: the tests' own JSON parser and
//! schema validator (`tests/json/`), and the limits of the committed schema,
//! `schemas/lumen-message-1.schema.json`. `cli.rs` and `tutorial.rs` pass every line `lumen`
//! prints through them; these tests show that they refuse what they must, so a pass there means
//! something.

mod json;
use json::{messages, parse, validate, Json, Schema, MESSAGE_SCHEMA};

/// Oracle: RFC 8259, section 7, by hand: every escape, and U+1F600 as a surrogate pair.
#[test]
fn the_parser_reads_every_escape_and_a_surrogate_pair() {
    let text = r#""q\" b\\ s\/ \b\f\n\r\t \u00e9 \u65E5 \ud83d\ude00""#;
    let want = "q\" b\\ s/ \u{8}\u{c}\n\r\t \u{e9} \u{65e5} \u{1f600}";
    assert_eq!(parse(text), Ok(Json::String(want.to_owned())));
}

/// Oracle: RFC 8259's grammar. Each text breaks it in one place, or repeats a key, which no
/// message may do. Witness count: 18 texts, each refused.
#[test]
fn the_parser_refuses_what_rfc_8259_refuses_and_a_repeated_key() {
    let refused = [
        "",
        " ",
        "{\"a\":1,}",
        "[1,]",
        "{'a':1}",
        "{\"a\" 1}",
        "{\"a\":1,\"a\":2}",
        "01",
        "-",
        "1.",
        "1e",
        "tru",
        "\"\u{1}\"",
        "\"\\x\"",
        "\"\\ud800\"",
        "\"\\udc00\"",
        "\"open",
        "{\"a\":1} {}",
    ];
    for text in refused {
        assert!(parse(text).is_err(), "{text:?} was accepted: {:?}", parse(text));
    }
}

/// Oracle: RFC 8259's number grammar. A number with no fraction and no exponent is an integer,
/// `u64::MAX` included; any other is kept apart, so the schema's `integer` refuses it.
#[test]
fn the_parser_keeps_integers_apart_from_other_numbers() {
    assert_eq!(parse("18446744073709551615"), Ok(Json::Integer(i128::from(u64::MAX))));
    assert_eq!(parse("-0"), Ok(Json::Integer(0)));
    assert_eq!(parse("1.0"), Ok(Json::Number("1.0".to_owned())));
    assert_eq!(parse("1e3"), Ok(Json::Number("1e3".to_owned())));
}

/// A schema with a keyword the validator does not apply is refused, wherever the keyword is, so
/// the committed schema cannot use one the validator would skip.
#[test]
fn the_validator_refuses_a_schema_with_a_keyword_it_does_not_apply() {
    let refused = [
        r#"{"pattern":"x"}"#,
        r#"{"properties":{"a":{"format":"uri"}}}"#,
        r#"{"$defs":{"a":{"oneOf":[]}}}"#,
        r#"{"allOf":[{"multipleOf":2}]}"#,
        r#"{"additionalProperties":{"type":"string"}}"#,
        r#"{"$ref":"other.json/x"}"#,
    ];
    for text in refused {
        assert!(Schema::new(text).is_err(), "{text} was accepted");
    }
    assert!(Schema::new(MESSAGE_SCHEMA).is_ok());
}

/// A `provenance` line as the command writes it for `lumen render --out first.png`, from the
/// command reference.
const PROVENANCE: &str = concat!(
    r#"{"schema":"lumen-message/1","type":"provenance","scene":"lumen-reference-scene/4","#,
    r#""integrator":"lumen-diffuse-path/1","shading":"bunny-diffuse-shading/1","#,
    r#""sampler":"bunny-sobol-owen/1","tone":"bunny-tone-srgb/1","#,
    r#""encoding":"bunny-rgba8-opaque/1","bunny":"2cd551e248d55407a8f27e84dcb26d1b1d8768bd","#,
    r#""width":320,"height":180,"pixels":57600,"samples":4,"seed":0,"bounces":1,"#,
    r#""scene_content":"sha256:f2405288d483691cd3ec16ac2c96de641ea24d26ced3febc1f44c3a13feb3594"}"#
);

/// A `result` line, with distinct numbers.
const RESULT: &str = concat!(
    r#"{"schema":"lumen-message/1","type":"result","width":8,"height":4,"threads":4,"#,
    r#""threads_asked":6,"band_rows":1,"rays":{"total":70,"closest":40,"shadow":30},"#,
    r#""image":"sha256:d6e4ff7d768e266a30e54a04d62f6a13aeeebd2f6f68f8783faaaff9c7f505a8","#,
    r#""png":{"path":"a.png","bytes":123}}"#
);

/// A `timings` line.
const TIMINGS: &str = concat!(
    r#"{"schema":"lumen-message/1","type":"timings","scene_us":1,"render_us":2,"#,
    r#""hash_us":3,"png_us":4,"total_us":10}"#
);

/// The schema's violations of `line` with the member at `path` (keys joined by `.`) set to the
/// JSON `value`.
fn violations(line: &str, path: &str, value: &str) -> Vec<String> {
    let schema = Schema::new(MESSAGE_SCHEMA).expect("the committed schema is in the subset");
    let mut message = parse(line).expect("a message");
    let value = parse(value).expect("a value");
    let mut at = &mut message;
    for key in path.split('.') {
        let Json::Object(members) = at else { panic!("{path}: not an object") };
        at = members.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v).expect(path);
    }
    *at = value;
    validate(&schema, &message)
}

/// Each range limit of the schema, as its description states it: the message line, the member,
/// the values exactly on the limits, which are accepted, and the values one past them, which are
/// refused.
const LIMITS: [(&str, &str, [&str; 2], [&str; 2]); 16] = [
    (PROVENANCE, "width", ["1", "32768"], ["0", "32769"]),
    (PROVENANCE, "height", ["1", "32768"], ["0", "32769"]),
    (PROVENANCE, "pixels", ["1", "134217728"], ["0", "134217729"]),
    (PROVENANCE, "samples", ["1", "1024"], ["0", "1025"]),
    (PROVENANCE, "seed", ["0", "4294967295"], ["-1", "4294967296"]),
    (PROVENANCE, "bounces", ["0", "18446744073709551615"], ["-1", "18446744073709551616"]),
    (
        PROVENANCE,
        "bunny",
        [
            r#""0123456789012345678901234567890123456789""#,
            r#""2cd551e248d55407a8f27e84dcb26d1b1d8768bd""#,
        ],
        [
            r#""012345678901234567890123456789012345678""#,
            r#""01234567890123456789012345678901234567890""#,
        ],
    ),
    (
        PROVENANCE,
        "scene_content",
        [
            r#""sha256:0000000000000000000000000000000000000000000000000000000000000000""#,
            r#""sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff""#,
        ],
        [
            r#""sha256:000000000000000000000000000000000000000000000000000000000000000""#,
            r#""sha256:00000000000000000000000000000000000000000000000000000000000000000""#,
        ],
    ),
    (RESULT, "threads", ["1", "256"], ["0", "257"]),
    (RESULT, "threads_asked", ["1", "256"], ["0", "257"]),
    (RESULT, "band_rows", ["1", "4294967295"], ["0", "4294967296"]),
    (RESULT, "rays.total", ["0", "18446744073709551615"], ["-1", "18446744073709551616"]),
    (RESULT, "png.bytes", ["0", "18446744073709551615"], ["-1", "18446744073709551616"]),
    (TIMINGS, "render_us", ["0", "18446744073709551615"], ["-1", "18446744073709551616"]),
    (TIMINGS, "total_us", ["0", "18446744073709551615"], ["-1", "18446744073709551616"]),
    (
        RESULT,
        "image",
        [
            r#""sha256:0000000000000000000000000000000000000000000000000000000000000000""#,
            r#""sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff""#,
        ],
        [
            r#""sha256:""#,
            r#""sha256:00000000000000000000000000000000000000000000000000000000000000000""#,
        ],
    ),
];

/// Oracle: the limits the schema's descriptions state (and the command's own limits: sizes
/// `1..=32768`, `2^27` pixels, samples `1..=1024`, threads `1..=256`, a `u32` seed and band
/// height, `u64` counts and times, a 40-digit commit and a 71-character `sha256:` hash).
/// Witness count: 64 values, 32 on a limit and 32 one past it.
#[test]
fn every_range_limit_of_the_schema_holds_exactly_at_its_edge() {
    let mut checked = 0;
    for (line, path, accepted, refused) in LIMITS {
        for value in accepted {
            assert_eq!(violations(line, path, value), Vec::<String>::new(), "{path} = {value}");
            checked += 1;
        }
        for value in refused {
            assert!(!violations(line, path, value).is_empty(), "{path} = {value} was accepted");
            checked += 1;
        }
    }
    assert_eq!(checked, 64);
}

/// A member missing, of another type, or a float where an integer belongs is refused.
#[test]
fn a_message_missing_a_member_or_with_a_wrong_type_is_refused() {
    let schema = Schema::new(MESSAGE_SCHEMA).expect("the committed schema is in the subset");
    let without = PROVENANCE.replace(r#","bounces":1"#, "");
    assert!(!validate(&schema, &parse(&without).expect("a message")).is_empty(), "{without}");
    assert!(!violations(PROVENANCE, "width", r#""320""#).is_empty());
    assert!(!violations(PROVENANCE, "width", "320.0").is_empty());
    assert!(!violations(RESULT, "png", r#""a.png""#).is_empty());
    assert!(violations(RESULT, "png", "null").is_empty());
    assert!(!violations(TIMINGS, "schema", r#""lumen-message/2""#).is_empty());
}

#[test]
#[should_panic(expected = "expected a value")]
fn messages_refuses_a_line_that_is_not_json() {
    messages("scene lumen-reference-scene/4\n");
}

#[test]
#[should_panic(expected = "lumen-message/2")]
fn messages_refuses_a_line_of_another_schema() {
    messages("{\"schema\":\"lumen-message/2\",\"type\":\"help\",\"usage\":\"u\"}\n");
}

#[test]
#[should_panic(expected = "unknown type")]
fn messages_refuses_a_line_of_a_type_the_command_does_not_print() {
    messages("{\"schema\":\"lumen-message/1\",\"type\":\"progress\"}\n");
}

#[test]
#[should_panic(expected = "breaks the schema")]
fn messages_refuses_a_line_that_breaks_the_schema() {
    messages("{\"schema\":\"lumen-message/1\",\"type\":\"help\"}\n");
}

#[test]
#[should_panic(expected = "no line end")]
fn messages_refuses_output_without_a_final_line_end() {
    messages(&format!("{TIMINGS}\n{TIMINGS}"));
}

/// Two messages on one line are not one JSON value.
#[test]
#[should_panic(expected = "text after the value")]
fn messages_refuses_two_messages_on_one_line() {
    messages(&format!("{TIMINGS}{TIMINGS}\n"));
}

/// The three hand-written lines above validate, so each limit test changes one thing.
#[test]
fn the_example_lines_validate() {
    let printed = messages(&format!("{PROVENANCE}\n{RESULT}\n{TIMINGS}\n"));
    assert_eq!(printed.len(), 3);
}

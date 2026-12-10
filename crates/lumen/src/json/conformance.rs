//! The reader's conformance list: documents it must accept and documents it must refuse, each
//! with its source.
//!
//! Source: all 318 parsing cases of Nicolas Seriot's `JSONTestSuite` (`test_parsing/`, MIT licence,
//! <https://github.com/nst/JSONTestSuite>, read at commit `1ef36fa0`), by name. No file of the
//! suite is copied: each document here was written by hand from the case's name and from RFC
//! 8259, so a few differ in detail from the suite's bytes while testing the same thing. The
//! suite's prefixes are its categories: `y_` must be accepted, `n_` must be refused and `i_`
//! is left to the implementation. Rows named `lumen_` are this reader's own decisions.
//!
//! Oracle: for `y_` and `n_`, RFC 8259 and the suite's category; for `i_` and `lumen_`, the
//! contract in the module documentation (`json.rs`). The kind of each refusal was worked out by
//! hand from that contract: where the reader first finds the fault, and what it finds there.
//! Two `y_` rows are refused on purpose, because the reader refuses a duplicate key (RFC 8259,
//! section 4, says only that names SHOULD be unique); they are listed in [`DEVIATIONS`].

use super::*;

/// A document: literal bytes, or a unit repeated (too long to write out).
#[derive(Clone, Copy)]
enum Doc {
    Text(&'static [u8]),
    /// `unit` repeated `count` times.
    Repeat(&'static [u8], usize),
    /// `count` opening brackets and `count` closing ones.
    Nested(usize),
}

impl Doc {
    fn bytes(self) -> Vec<u8> {
        match self {
            Doc::Text(bytes) => bytes.to_vec(),
            Doc::Repeat(unit, count) => unit.repeat(count),
            Doc::Nested(count) => [vec![b'['; count], vec![b']'; count]].concat(),
        }
    }
}

/// What the reader does with a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Expect {
    Accept,
    Refuse(Kind),
}

/// The kind of a refusal, without its details.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    End,
    Byte,
    Control,
    Utf8,
    Surrogate,
    Duplicate,
    Deep,
    Large,
}

const Y: Expect = Expect::Accept;
const END: Expect = Expect::Refuse(Kind::End);
const BYTE: Expect = Expect::Refuse(Kind::Byte);
const CTRL: Expect = Expect::Refuse(Kind::Control);
const UTF8: Expect = Expect::Refuse(Kind::Utf8);
const SURR: Expect = Expect::Refuse(Kind::Surrogate);
const DUP: Expect = Expect::Refuse(Kind::Duplicate);
const DEEP: Expect = Expect::Refuse(Kind::Deep);

use Doc::{Nested, Repeat, Text};

/// The `y_` cases this reader refuses, and why.
const DEVIATIONS: &[&str] = &[
    "y_object_duplicated_key",           // a duplicate key is refused (json.rs)
    "y_object_duplicated_key_and_value", // the same, even with an equal value
];

/// Every case: its name, its document and what the reader must do with it, under the default
/// limits (128 levels, 16 MiB).
#[rustfmt::skip]
const CASES: &[(&str, Doc, Expect)] = &[
    ("y_array_arraysWithSpaces", Text(b"[[]   ]"), Y),
    ("y_array_empty-string", Text(br#"[""]"#), Y),
    ("y_array_empty", Text(b"[]"), Y),
    ("y_array_ending_with_newline", Text(b"[\"a\"]\n"), Y),
    ("y_array_false", Text(b"[false]"), Y),
    ("y_array_heterogeneous", Text(br#"[null, 1, "1", {}]"#), Y),
    ("y_array_null", Text(b"[null]"), Y),
    ("y_array_with_1_and_newline", Text(b"[1\n]"), Y),
    ("y_array_with_leading_space", Text(b" [1]"), Y),
    ("y_array_with_several_null", Text(b"[1,null,null,null,2]"), Y),
    ("y_array_with_trailing_space", Text(b"[2] "), Y),
    ("y_number", Text(b"[123e65]"), Y),
    ("y_number_0e+1", Text(b"[0e+1]"), Y),
    ("y_number_0e1", Text(b"[0e1]"), Y),
    ("y_number_after_space", Text(b"[ 4]"), Y),
    ("y_number_double_close_to_zero", Text(b"[-0.00000000000000000000000000000000000000001]"), Y),
    ("y_number_int_with_exp", Text(b"[20e1]"), Y),
    ("y_number_minus_zero", Text(b"[-0]"), Y),
    ("y_number_negative_int", Text(b"[-123]"), Y),
    ("y_number_negative_one", Text(b"[-1]"), Y),
    ("y_number_negative_zero", Text(b"[-0]"), Y),
    ("y_number_real_capital_e", Text(b"[1E22]"), Y),
    ("y_number_real_capital_e_neg_exp", Text(b"[1E-2]"), Y),
    ("y_number_real_capital_e_pos_exp", Text(b"[1E+2]"), Y),
    ("y_number_real_exponent", Text(b"[123e45]"), Y),
    ("y_number_real_fraction_exponent", Text(b"[123.456e78]"), Y),
    ("y_number_real_neg_exp", Text(b"[1e-2]"), Y),
    ("y_number_real_pos_exponent", Text(b"[1e+2]"), Y),
    ("y_number_simple_int", Text(b"[123]"), Y),
    ("y_number_simple_real", Text(b"[123.456789]"), Y),
    ("y_object", Text(br#"{"asd":"sdf", "dfg":"fgh"}"#), Y),
    ("y_object_basic", Text(br#"{"asd":"sdf"}"#), Y),
    ("y_object_duplicated_key", Text(br#"{"a":"b","a":"c"}"#), DUP),
    ("y_object_duplicated_key_and_value", Text(br#"{"a":"b","a":"b"}"#), DUP),
    ("y_object_empty", Text(b"{}"), Y),
    ("y_object_empty_key", Text(br#"{"":0}"#), Y),
    ("y_object_escaped_null_in_key", Text(br#"{"foo\u0000bar": 42}"#), Y),
    ("y_object_extreme_numbers", Text(br#"{ "min": -1.0e+28, "max": 1.0e+28 }"#), Y),
    ("y_object_long_strings", Text(br#"{"x":[{"id": "xxxxxxxxxxxxxxxxxxxxxxxx"}], "id": "xxxxxxxxxxxxxxxxxxxxxxxx"}"#), Y),
    ("y_object_simple", Text(br#"{"a":[]}"#), Y),
    ("y_object_string_unicode", Text(br#"{"title":"\u041f\u043e\u043b\u0442\u043e\u0440\u0430" }"#), Y),
    ("y_object_with_newlines", Text(b"{\n\"a\": \"b\"\n}"), Y),
    ("y_string_1_2_3_bytes_UTF-8_sequences", Text(br#"["\u0060\u012a\u12AB"]"#), Y),
    ("y_string_accepted_surrogate_pair", Text(br#"["\uD801\udc37"]"#), Y),
    ("y_string_accepted_surrogate_pairs", Text(br#"["\ud83d\ude39\ud83d\udc8d"]"#), Y),
    ("y_string_allowed_escapes", Text(br#"["\"\\\/\b\f\n\r\t"]"#), Y),
    ("y_string_backslash_and_u_escaped_zero", Text(br#"["\\u0000"]"#), Y),
    ("y_string_backslash_doublequotes", Text(br#"["\""]"#), Y),
    ("y_string_comments", Text(br#"["a/*b*/c/*d//e"]"#), Y),
    ("y_string_double_escape_a", Text(br#"["\\a"]"#), Y),
    ("y_string_double_escape_n", Text(br#"["\\n"]"#), Y),
    ("y_string_escaped_control_character", Text(br#"["\u0012"]"#), Y),
    ("y_string_escaped_noncharacter", Text(br#"["\uFFFF"]"#), Y),
    ("y_string_in_array", Text(br#"["asd"]"#), Y),
    ("y_string_in_array_with_leading_space", Text(br#"[ "asd"]"#), Y),
    ("y_string_last_surrogates_1_and_2", Text(br#"["\uDBFF\uDFFF"]"#), Y),
    ("y_string_nbsp_uescaped", Text(br#"["new\u00A0line"]"#), Y),
    ("y_string_nonCharacterInUTF-8_U+10FFFF", Text("[\"\u{10FFFF}\"]".as_bytes()), Y),
    ("y_string_nonCharacterInUTF-8_U+FFFF", Text("[\"\u{FFFF}\"]".as_bytes()), Y),
    ("y_string_null_escape", Text(br#"["\u0000"]"#), Y),
    ("y_string_one-byte-utf-8", Text(br#"["\u002c"]"#), Y),
    ("y_string_pi", Text("[\"\u{3C0}\"]".as_bytes()), Y),
    ("y_string_reservedCharacterInUTF-8_U+1BFFF", Text("[\"\u{1BFFF}\"]".as_bytes()), Y),
    ("y_string_simple_ascii", Text(br#"["asd "]"#), Y),
    ("y_string_space", Text(br#"" ""#), Y),
    ("y_string_surrogates_U+1D11E_MUSICAL_SYMBOL_G_CLEF", Text(br#"["\uD834\uDd1e"]"#), Y),
    ("y_string_three-byte-utf-8", Text(br#"["\u0821"]"#), Y),
    ("y_string_two-byte-utf-8", Text(br#"["\u0123"]"#), Y),
    ("y_string_u+2028_line_sep", Text("[\"\u{2028}\"]".as_bytes()), Y),
    ("y_string_u+2029_par_sep", Text("[\"\u{2029}\"]".as_bytes()), Y),
    ("y_string_uEscape", Text(br#"["\u0061\u30af\u30EA\u30b9"]"#), Y),
    ("y_string_uescaped_newline", Text(br#"["new\u000Aline"]"#), Y),
    ("y_string_unescaped_char_delete", Text(b"[\"\x7f\"]"), Y),
    ("y_string_unicode", Text(br#"["\uA66D"]"#), Y),
    ("y_string_unicodeEscapedBackslash", Text(br#"["\u005C"]"#), Y),
    ("y_string_unicode_2", Text("[\"\u{2342}\u{3234}\u{2342}\"]".as_bytes()), Y),
    ("y_string_unicode_U+10FFFE_nonchar", Text(br#"["\uDBFF\uDFFE"]"#), Y),
    ("y_string_unicode_U+1FFFE_nonchar", Text(br#"["\uD83F\uDFFE"]"#), Y),
    ("y_string_unicode_U+200B_ZERO_WIDTH_SPACE", Text(br#"["\u200B"]"#), Y),
    ("y_string_unicode_U+2064_invisible_plus", Text(br#"["\u2064"]"#), Y),
    ("y_string_unicode_U+FDD0_nonchar", Text(br#"["\uFDD0"]"#), Y),
    ("y_string_unicode_U+FFFE_nonchar", Text(br#"["\uFFFE"]"#), Y),
    ("y_string_unicode_escaped_double_quote", Text(br#"["\u0022"]"#), Y),
    ("y_string_utf8", Text("[\"\u{20AC}\u{1D11E}\"]".as_bytes()), Y),
    ("y_string_with_del_character", Text(b"[\"a\x7fa\"]"), Y),
    ("y_structure_lonely_false", Text(b"false"), Y),
    ("y_structure_lonely_int", Text(b"42"), Y),
    ("y_structure_lonely_negative_real", Text(b"-0.1"), Y),
    ("y_structure_lonely_null", Text(b"null"), Y),
    ("y_structure_lonely_string", Text(br#""asd""#), Y),
    ("y_structure_lonely_true", Text(b"true"), Y),
    ("y_structure_string_empty", Text(br#""""#), Y),
    ("y_structure_trailing_newline", Text(b"[\"a\"]\n"), Y),
    ("y_structure_true_in_array", Text(b"[true]"), Y),
    ("y_structure_whitespace_array", Text(b" [] "), Y),
    ("n_array_1_true_without_comma", Text(b"[1 true]"), BYTE),
    ("n_array_a_invalid_utf8", Text(b"[a\xe5]"), BYTE),
    ("n_array_colon_instead_of_comma", Text(br#"["": 1]"#), BYTE),
    ("n_array_comma_after_close", Text(br#"[""],"#), BYTE),
    ("n_array_comma_and_number", Text(b"[,1]"), BYTE),
    ("n_array_double_comma", Text(b"[1,,2]"), BYTE),
    ("n_array_double_extra_comma", Text(br#"["x",,]"#), BYTE),
    ("n_array_extra_close", Text(br#"["x"]]"#), BYTE),
    ("n_array_extra_comma", Text(br#"["",]"#), BYTE),
    ("n_array_incomplete", Text(br#"["x""#), END),
    ("n_array_incomplete_invalid_value", Text(b"[x"), BYTE),
    ("n_array_inner_array_no_comma", Text(b"[3[4]]"), BYTE),
    ("n_array_invalid_utf8", Text(b"[\xff]"), BYTE),
    ("n_array_items_separated_by_semicolon", Text(b"[1:2]"), BYTE),
    ("n_array_just_comma", Text(b"[,]"), BYTE),
    ("n_array_just_minus", Text(b"[-]"), BYTE),
    ("n_array_missing_value", Text(br#"[   , ""]"#), BYTE),
    ("n_array_newlines_unclosed", Text(b"[\"a\",\n4\n,1,"), END),
    ("n_array_number_and_comma", Text(b"[1,]"), BYTE),
    ("n_array_number_and_several_commas", Text(b"[1,,]"), BYTE),
    ("n_array_spaces_vertical_tab_formfeed", Text(b"[\"\x0ba\"\\f]"), CTRL),
    ("n_array_star_inside", Text(b"[*]"), BYTE),
    ("n_array_unclosed", Text(br#"[""#), END),
    ("n_array_unclosed_trailing_comma", Text(b"[1,"), END),
    ("n_array_unclosed_with_new_lines", Text(b"[1,\n1\n,1"), END),
    ("n_array_unclosed_with_object_inside", Text(b"[{}"), END),
    ("n_incomplete_false", Text(b"[fals]"), BYTE),
    ("n_incomplete_null", Text(b"[nul]"), BYTE),
    ("n_incomplete_true", Text(b"[tru]"), BYTE),
    ("n_multidigit_number_then_00", Text(b"123\x00"), BYTE),
    ("n_number_++", Text(b"[++1234]"), BYTE),
    ("n_number_+1", Text(b"[+1]"), BYTE),
    ("n_number_+Inf", Text(b"[+Inf]"), BYTE),
    ("n_number_-01", Text(b"[-01]"), BYTE),
    ("n_number_-1.0.", Text(b"[-1.0.]"), BYTE),
    ("n_number_-2.", Text(b"[-2.]"), BYTE),
    ("n_number_-NaN", Text(b"[-NaN]"), BYTE),
    ("n_number_.-1", Text(b"[.-1]"), BYTE),
    ("n_number_.2e-3", Text(b"[.2e-3]"), BYTE),
    ("n_number_0.1.2", Text(b"[0.1.2]"), BYTE),
    ("n_number_0.3e+", Text(b"[0.3e+]"), BYTE),
    ("n_number_0.3e", Text(b"[0.3e]"), BYTE),
    ("n_number_0.e1", Text(b"[0.e1]"), BYTE),
    ("n_number_0_capital_E+", Text(b"[0E+]"), BYTE),
    ("n_number_0_capital_E", Text(b"[0E]"), BYTE),
    ("n_number_0e+", Text(b"[0e+]"), BYTE),
    ("n_number_0e", Text(b"[0e]"), BYTE),
    ("n_number_1.0e+", Text(b"[1.0e+]"), BYTE),
    ("n_number_1.0e-", Text(b"[1.0e-]"), BYTE),
    ("n_number_1.0e", Text(b"[1.0e]"), BYTE),
    ("n_number_1_000", Text(b"[1 000.0]"), BYTE),
    ("n_number_1eE2", Text(b"[1eE2]"), BYTE),
    ("n_number_2.e+3", Text(b"[2.e+3]"), BYTE),
    ("n_number_2.e-3", Text(b"[2.e-3]"), BYTE),
    ("n_number_2.e3", Text(b"[2.e3]"), BYTE),
    ("n_number_9.e+", Text(b"[9.e+]"), BYTE),
    ("n_number_Inf", Text(b"[Inf]"), BYTE),
    ("n_number_NaN", Text(b"[NaN]"), BYTE),
    ("n_number_U+FF11_fullwidth_digit_one", Text("[\u{FF11}]".as_bytes()), BYTE),
    ("n_number_expression", Text(b"[1+2]"), BYTE),
    ("n_number_hex_1_digit", Text(b"[0x1]"), BYTE),
    ("n_number_hex_2_digits", Text(b"[0x42]"), BYTE),
    ("n_number_infinity", Text(b"[Infinity]"), BYTE),
    ("n_number_invalid+-", Text(b"[0e+-1]"), BYTE),
    ("n_number_invalid-negative-real", Text(b"[-123.123foo]"), BYTE),
    ("n_number_invalid-utf-8-in-bigger-int", Text(b"[123\xe5]"), BYTE),
    ("n_number_invalid-utf-8-in-exponent", Text(b"[1e1\xe5]"), BYTE),
    ("n_number_invalid-utf-8-in-int", Text(b"[0\xe5]"), BYTE),
    ("n_number_minus_infinity", Text(b"[-Infinity]"), BYTE),
    ("n_number_minus_sign_with_trailing_garbage", Text(b"[-foo]"), BYTE),
    ("n_number_minus_space_1", Text(b"[- 1]"), BYTE),
    ("n_number_neg_int_starting_with_zero", Text(b"[-012]"), BYTE),
    ("n_number_neg_real_without_int_part", Text(b"[-.123]"), BYTE),
    ("n_number_neg_with_garbage_at_end", Text(b"[-1x]"), BYTE),
    ("n_number_real_garbage_after_e", Text(b"[1ea]"), BYTE),
    ("n_number_real_with_invalid_utf8_after_e", Text(b"[1e\xe5]"), BYTE),
    ("n_number_real_without_fractional_part", Text(b"[1.]"), BYTE),
    ("n_number_starting_with_dot", Text(b"[.123]"), BYTE),
    ("n_number_with_alpha", Text(b"[1.2a-3]"), BYTE),
    ("n_number_with_alpha_char", Text(b"[1.8011670033376514H-308]"), BYTE),
    ("n_number_with_leading_zero", Text(b"[012]"), BYTE),
    ("n_object_bad_value", Text(br#"["x", truth]"#), BYTE),
    ("n_object_bracket_key", Text(br#"{[: "x"}"#), BYTE),
    ("n_object_comma_instead_of_colon", Text(br#"{"x", null}"#), BYTE),
    ("n_object_double_colon", Text(br#"{"x"::"b"}"#), BYTE),
    ("n_object_emoji", Text("{\u{1F1E8}\u{1F1ED}}".as_bytes()), BYTE),
    ("n_object_garbage_at_end", Text(br#"{"a":"a" 123}"#), BYTE),
    ("n_object_key_with_single_quotes", Text(b"{key: 'value'}"), BYTE),
    ("n_object_lone_continuation_byte_in_key_and_trailing_comma", Text(b"{\"\xb9\":\"0\",}"), UTF8),
    ("n_object_missing_colon", Text(br#"{"a" b}"#), BYTE),
    ("n_object_missing_key", Text(br#"{:"b"}"#), BYTE),
    ("n_object_missing_semicolon", Text(br#"{"a" "b"}"#), BYTE),
    ("n_object_missing_value", Text(br#"{"a":"#), END),
    ("n_object_no-colon", Text(br#"{"a""#), END),
    ("n_object_non_string_key", Text(b"{1:1}"), BYTE),
    ("n_object_non_string_key_but_huge_number_instead", Text(b"{9999E9999:1}"), BYTE),
    ("n_object_repeated_null_null", Text(b"{null:null,null:null}"), BYTE),
    ("n_object_several_trailing_commas", Text(br#"{"id":0,,,,,}"#), BYTE),
    ("n_object_single_quote", Text(b"{'a':0}"), BYTE),
    ("n_object_trailing_comma", Text(br#"{"id":0,}"#), BYTE),
    ("n_object_trailing_comment", Text(br#"{"a":"b"}/**/"#), BYTE),
    ("n_object_trailing_comment_open", Text(br#"{"a":"b"}/**//"#), BYTE),
    ("n_object_trailing_comment_slash_open", Text(br#"{"a":"b"}//"#), BYTE),
    ("n_object_trailing_comment_slash_open_incomplete", Text(br#"{"a":"b"}/"#), BYTE),
    ("n_object_two_commas_in_a_row", Text(br#"{"a":"b",,"c":"d"}"#), BYTE),
    ("n_object_unquoted_key", Text(br#"{a: "b"}"#), BYTE),
    ("n_object_unterminated-value", Text(br#"{"a":"a"#), END),
    ("n_object_with_single_string", Text(br#"{ "foo" : "bar", "a" }"#), BYTE),
    ("n_object_with_trailing_garbage", Text(br#"{"a":"b"}#"#), BYTE),
    ("n_single_space", Text(b" "), END),
    ("n_string_1_surrogate_then_escape", Text(br#"["\uD800\"]"#), SURR),
    ("n_string_1_surrogate_then_escape_u", Text(br#"["\uD800\u"]"#), BYTE),
    ("n_string_1_surrogate_then_escape_u1", Text(br#"["\uD800\u1"]"#), BYTE),
    ("n_string_1_surrogate_then_escape_u1x", Text(br#"["\uD800\u1x"]"#), BYTE),
    ("n_string_accentuated_char_no_quotes", Text("[\u{E9}]".as_bytes()), BYTE),
    ("n_string_backslash_00", Text(b"[\"\\\x00\"]"), BYTE),
    ("n_string_escape_x", Text(br#"["\x00"]"#), BYTE),
    ("n_string_escaped_backslash_bad", Text(br#"["\\\"]"#), END),
    ("n_string_escaped_ctrl_char_tab", Text(b"[\"\\\t\"]"), BYTE),
    ("n_string_escaped_emoji", Text("[\"\\\u{1F300}\"]".as_bytes()), BYTE),
    ("n_string_incomplete_escape", Text(br#"["\"]"#), END),
    ("n_string_incomplete_escaped_character", Text(br#"["\u00A"]"#), BYTE),
    ("n_string_incomplete_surrogate", Text(br#"["\uD834\uDd"]"#), BYTE),
    ("n_string_incomplete_surrogate_escape_invalid", Text(br#"["\uD800\uD800\x"]"#), SURR),
    ("n_string_invalid-utf-8-in-escape", Text(b"[\"\\u\xe5\"]"), BYTE),
    ("n_string_invalid_backslash_esc", Text(br#"["\a"]"#), BYTE),
    ("n_string_invalid_unicode_escape", Text(br#"["\uqqqq"]"#), BYTE),
    ("n_string_invalid_utf8_after_escape", Text(b"[\"\\\xe5\"]"), BYTE),
    ("n_string_leading_uescaped_thinspace", Text(br#"[\u0020"asd"]"#), BYTE),
    ("n_string_no_quotes_with_bad_escape", Text(br"[\n]"), BYTE),
    ("n_string_single_doublequote", Text(b"\""), END),
    ("n_string_single_quote", Text(b"['single quote']"), BYTE),
    ("n_string_single_string_no_double_quotes", Text(b"abc"), BYTE),
    ("n_string_start_escape_unclosed", Text(br#"["\"#), END),
    ("n_string_unescaped_ctrl_char", Text(b"[\"a\x00a\"]"), CTRL),
    ("n_string_unescaped_newline", Text(b"[\"new\nline\"]"), CTRL),
    ("n_string_unescaped_tab", Text(b"[\"\t\"]"), CTRL),
    ("n_string_unicode_CapitalU", Text(br#""\UA66D""#), BYTE),
    ("n_string_with_trailing_garbage", Text(br#"""x"#), BYTE),
    ("n_structure_100000_opening_arrays", Repeat(b"[", 100_000), DEEP),
    ("n_structure_U+2060_word_joined", Text("[\u{2060}]".as_bytes()), BYTE),
    ("n_structure_UTF8_BOM_no_data", Text(b"\xef\xbb\xbf"), BYTE),
    ("n_structure_angle_bracket_.", Text(b"<.>"), BYTE),
    ("n_structure_angle_bracket_null", Text(b"[<null>]"), BYTE),
    ("n_structure_array_trailing_garbage", Text(b"[1]x"), BYTE),
    ("n_structure_array_with_extra_array_close", Text(b"[1]]"), BYTE),
    ("n_structure_array_with_unclosed_string", Text(br#"["asd]"#), END),
    ("n_structure_ascii-unicode-identifier", Text("a\u{E5}".as_bytes()), BYTE),
    ("n_structure_capitalized_True", Text(b"[True]"), BYTE),
    ("n_structure_close_unopened_array", Text(b"1]"), BYTE),
    ("n_structure_comma_instead_of_closing_brace", Text(br#"{"x": true,"#), END),
    ("n_structure_double_array", Text(b"[][]"), BYTE),
    ("n_structure_end_array", Text(b"]"), BYTE),
    ("n_structure_incomplete_UTF8_BOM", Text(b"\xef\xbb{}"), BYTE),
    ("n_structure_lone-invalid-utf-8", Text(b"\xe5"), BYTE),
    ("n_structure_lone-open-bracket", Text(b"["), END),
    ("n_structure_no_data", Text(b""), END),
    ("n_structure_null-byte-outside-string", Text(b"[\x00]"), BYTE),
    ("n_structure_number_with_trailing_garbage", Text(b"2@"), BYTE),
    ("n_structure_object_followed_by_closing_object", Text(b"{}}"), BYTE),
    ("n_structure_object_unclosed_no_value", Text(br#"{"":"#), END),
    ("n_structure_object_with_comment", Text(br#"{"a":/*comment*/"b"}"#), BYTE),
    ("n_structure_object_with_trailing_garbage", Text(br#"{"a": true} "x""#), BYTE),
    ("n_structure_open_array_apostrophe", Text(b"['"), BYTE),
    ("n_structure_open_array_comma", Text(b"[,"), BYTE),
    ("n_structure_open_array_object", Repeat(br#"[{"":"#, 50_000), DEEP),
    ("n_structure_open_array_open_object", Text(b"[{"), END),
    ("n_structure_open_array_open_string", Text(br#"["a"#), END),
    ("n_structure_open_array_string", Text(br#"["a""#), END),
    ("n_structure_open_object", Text(b"{"), END),
    ("n_structure_open_object_close_array", Text(b"{]"), BYTE),
    ("n_structure_open_object_comma", Text(b"{,"), BYTE),
    ("n_structure_open_object_open_array", Text(b"{["), BYTE),
    ("n_structure_open_object_open_string", Text(br#"{"a"#), END),
    ("n_structure_open_object_string_with_apostrophes", Text(b"{'a'"), BYTE),
    ("n_structure_open_open", Text(br#"["\{["\{["\{["\{"#), BYTE),
    ("n_structure_single_eacute", Text(b"\xe9"), BYTE),
    ("n_structure_single_star", Text(b"*"), BYTE),
    ("n_structure_trailing_#", Text(br#"{"a":"b"}#{}"#), BYTE),
    ("n_structure_uescaped_LF_before_string", Text(br#"[\u000A""]"#), BYTE),
    ("n_structure_unclosed_array", Text(b"[1"), END),
    ("n_structure_unclosed_array_partial_null", Text(b"[ false, nul"), END),
    ("n_structure_unclosed_array_unfinished_false", Text(b"[ true, fals"), END),
    ("n_structure_unclosed_array_unfinished_true", Text(b"[ false, tru"), END),
    ("n_structure_unclosed_object", Text(br#"{"asd":"asd""#), END),
    ("n_structure_unicode-identifier", Text("\u{E5}".as_bytes()), BYTE),
    ("n_structure_whitespace_U+2060_word_joiner", Text("[\u{2060}]".as_bytes()), BYTE),
    ("n_structure_whitespace_formfeed", Text(b"[\x0c]"), BYTE),
    // Implementation-defined. Numbers: every token the grammar admits is kept, whatever its size.
    ("i_number_double_huge_neg_exp", Text(b"[123.456e-789]"), Y),
    ("i_number_huge_exp", Text(b"[0.4e00669999999999999999999999999999999999999999999999969999999006]"), Y),
    ("i_number_neg_int_huge_exp", Text(b"[-1e+9999]"), Y),
    ("i_number_pos_double_huge_exp", Text(b"[1.5e+9999]"), Y),
    ("i_number_real_neg_overflow", Text(b"[-123123e100000]"), Y),
    ("i_number_real_pos_overflow", Text(b"[123123e100000]"), Y),
    ("i_number_real_underflow", Text(b"[123e-10000000]"), Y),
    ("i_number_too_big_neg_int", Text(b"[-123123123123123123123123123123]"), Y),
    ("i_number_too_big_pos_int", Text(b"[100000000000000000000]"), Y),
    ("i_number_very_big_negative_int", Text(b"[-237462374673276894279832749832423479823246327846]"), Y),
    // Surrogates: an escape of one that is not half of a pair is refused.
    ("i_object_key_lone_2nd_surrogate", Text(br#"{"\uDFAA":0}"#), SURR),
    ("i_string_1st_surrogate_but_2nd_missing", Text(br#"["\uDADA"]"#), SURR),
    ("i_string_1st_valid_surrogate_2nd_invalid", Text(br#"["\uD888\u1234"]"#), SURR),
    ("i_string_incomplete_surrogate_and_escape_valid", Text(br#"["\uD800\n"]"#), SURR),
    ("i_string_incomplete_surrogate_pair", Text(br#"["\uDd1ea"]"#), SURR),
    ("i_string_incomplete_surrogates_escape_valid", Text(br#"["\uD800\uD800\n"]"#), SURR),
    ("i_string_invalid_lonely_surrogate", Text(br#"["\ud800"]"#), SURR),
    ("i_string_invalid_surrogate", Text(br#"["\ud800abc"]"#), SURR),
    ("i_string_inverted_surrogates_U+1D11E", Text(br#"["\uDd1e\uD834"]"#), SURR),
    ("i_string_lone_second_surrogate", Text(br#"["\uDFAA"]"#), SURR),
    // Encodings: the input is UTF-8, with no byte order mark; anything else is refused.
    ("i_string_UTF-16LE_with_BOM", Text(b"\xff\xfe[\x00\"\x00\xe9\x00\"\x00]\x00"), BYTE),
    ("i_string_UTF-8_invalid_sequence", Text(b"[\"\xe6\x97\xa5\xd1\x88\xfa\"]"), UTF8),
    ("i_string_UTF8_surrogate_U+D800", Text(b"[\"\xed\xa0\x80\"]"), UTF8),
    ("i_string_invalid_utf-8", Text(b"[\"\xff\"]"), UTF8),
    ("i_string_iso_latin_1", Text(b"[\"\xe9\"]"), UTF8),
    ("i_string_lone_utf8_continuation_byte", Text(b"[\"\x81\"]"), UTF8),
    ("i_string_not_in_unicode_range", Text(b"[\"\xf4\xbf\xbf\xbf\"]"), UTF8),
    ("i_string_overlong_sequence_2_bytes", Text(b"[\"\xc0\xaf\"]"), UTF8),
    ("i_string_overlong_sequence_6_bytes", Text(b"[\"\xfc\x83\xbf\xbf\xbf\xbf\"]"), UTF8),
    ("i_string_overlong_sequence_6_bytes_null", Text(b"[\"\xfc\x80\x80\x80\x80\x80\"]"), UTF8),
    ("i_string_truncated-utf-8", Text(b"[\"\xe0\xff\"]"), UTF8),
    ("i_string_utf16BE_no_BOM", Text(b"\x00[\x00\"\x00\xe9\x00\"\x00]"), BYTE),
    ("i_string_utf16LE_no_BOM", Text(b"[\x00\"\x00\xe9\x00\"\x00]\x00"), BYTE),
    ("i_structure_UTF-8_BOM_empty_object", Text(b"\xef\xbb\xbf{}"), BYTE),
    // Depth: past the default limit of 128 open containers.
    ("i_structure_500_nested_arrays", Nested(500), DEEP),
    // This reader's own decisions (json.rs).
    ("lumen_duplicate_key_after_decoding_escapes", Text(br#"{"a":1,"\u0061":2}"#), DUP),
    ("lumen_equal_keys_in_different_objects", Text(br#"{"a":{"a":1},"b":{"a":2}}"#), Y),
    ("lumen_carriage_return_line_feed_white_space", Text(b"[1,\r\n2]\r\n"), Y),
    ("lumen_nesting_at_the_default_limit", Nested(128), Y),
    ("lumen_nesting_one_past_the_default_limit", Nested(129), DEEP),
    ("lumen_thousand_digit_integer", Repeat(b"7", 1000), Y),
];

/// The kind of a refusal.
fn kind(error: &JsonError) -> Kind {
    match error.kind() {
        JsonErrorKind::UnexpectedEnd { .. } => Kind::End,
        JsonErrorKind::UnexpectedByte { .. } => Kind::Byte,
        JsonErrorKind::ControlCharacter { .. } => Kind::Control,
        JsonErrorKind::InvalidUtf8 => Kind::Utf8,
        JsonErrorKind::LoneSurrogate { .. } => Kind::Surrogate,
        JsonErrorKind::DuplicateKey { .. } => Kind::Duplicate,
        JsonErrorKind::TooDeep { .. } => Kind::Deep,
        JsonErrorKind::TooLarge { .. } => Kind::Large,
    }
}

/// Every listed case behaves as listed: accepted, or refused with the listed kind at a position
/// inside the document. Witness count: 324 cases (the suite's 318 and six of
/// this reader's own), of them 107 accepted.
#[test]
fn every_listed_document_behaves_as_listed() {
    let mut wrong = Vec::new();
    for &(name, doc, expect) in CASES {
        let bytes = doc.bytes();
        let actual = match parse_json(&bytes, JsonLimits::default()) {
            Ok(_) => Expect::Accept,
            Err(error) if error.offset() > bytes.len() => {
                wrong.push(format!("{name}: offset {} past the end", error.offset()));
                continue;
            }
            Err(error) => Expect::Refuse(kind(&error)),
        };
        if actual != expect {
            wrong.push(format!("{name}: listed {expect:?}, read {actual:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} cases differ:\n{}",
        wrong.len(),
        CASES.len(),
        wrong.join("\n")
    );
    let accepted = CASES.iter().filter(|(_, _, expect)| *expect == Expect::Accept).count();
    assert_eq!((CASES.len(), accepted), (324, 107), "the witness count changed");
}

/// The list keeps its source's categories: every `y_` case is accepted except the listed
/// deviations, every `n_` case is refused, and no name is listed twice.
#[test]
fn the_list_agrees_with_its_sources_categories() {
    let mut names: Vec<&str> = CASES.iter().map(|(name, _, _)| *name).collect();
    for &(name, _, expect) in CASES {
        let accepted = expect == Expect::Accept;
        match name.split('_').next() {
            Some("y") => assert_eq!(accepted, !DEVIATIONS.contains(&name), "{name}"),
            Some("n") => assert!(!accepted, "{name} is an n_ case listed as accepted"),
            Some("i" | "lumen") => {}
            _ => panic!("{name} has no category"),
        }
    }
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(names.len(), before, "a name is listed twice");
}

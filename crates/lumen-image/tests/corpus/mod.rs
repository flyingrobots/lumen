//! The committed zlib corpus (`README.md` beside this file): each stream with the bytes its
//! encoder was given. The streams were made outside this repository's build by
//! `make_corpus.py`, from `CPython`'s zlib and, where zlib cannot make the shape, a bit writer
//! checked against `zlib.decompress`; nothing here comes from the decoder under test.
#![allow(dead_code, reason = "each test crate that includes this file uses some of it")]

/// One corpus stream and the bytes it must decode to.
pub(crate) struct Case {
    /// The case's name: `<name>.zlib` in the corpus directory.
    pub(crate) name: &'static str,
    /// The zlib stream.
    pub(crate) stream: &'static [u8],
    /// The encoder's input.
    pub(crate) raw: &'static [u8],
}

macro_rules! case {
    ($name:literal, $raw:literal) => {
        Case {
            name: $name,
            stream: include_bytes!(concat!($name, ".zlib")),
            raw: include_bytes!(concat!($raw, ".raw")),
        }
    };
}

/// Every stream of the corpus, in the README's order. The nine `level_N` streams share one
/// input.
pub(crate) const CORPUS: [Case; 22] = [
    case!("empty", "empty"),
    case!("final_stored", "final_stored"),
    case!("fixed_strategy", "fixed_strategy"),
    case!("huffman_only", "huffman_only"),
    case!("level_1", "level_1"),
    case!("level_2", "level_1"),
    case!("level_3", "level_1"),
    case!("level_4", "level_1"),
    case!("level_5", "level_1"),
    case!("level_6", "level_1"),
    case!("level_7", "level_1"),
    case!("level_8", "level_1"),
    case!("level_9", "level_1"),
    case!("max_distance", "max_distance"),
    case!("noise", "noise"),
    case!("one_byte", "one_byte"),
    case!("rle", "rle"),
    case!("run_258", "run_258"),
    case!("short_text", "short_text"),
    case!("small_window", "small_window"),
    case!("stored_multi", "stored_multi"),
    case!("stored_small", "stored_small"),
];

/// The streams short enough to try at every byte: one of each block type (`stored_small` is
/// stored, `one_byte` and `empty` fixed, `short_text` and `run_258` dynamic) and
/// `final_stored`, which mixes a dynamic block with stored ones.
pub(crate) const SHORT: [&str; 6] =
    ["empty", "one_byte", "run_258", "short_text", "stored_small", "final_stored"];

/// The corpus case called `name`.
pub(crate) fn case(name: &str) -> &'static Case {
    CORPUS.iter().find(|case| case.name == name).unwrap()
}

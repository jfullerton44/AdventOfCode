//! Shared helpers for the Advent of Code 2026 solutions in `src/bin`.

use std::{env, fs, path::PathBuf};

/// Reads `inputs/dayNN.txt`, or `inputs/dayNN-example.txt` when `example` is true.
///
/// Paths are relative to this crate, so it works from any working directory.
pub fn read(day: u8, example: bool) -> String {
    let name = if example {
        format!("day{day:02}-example.txt")
    } else {
        format!("day{day:02}.txt")
    };
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("couldn't read {}: {e}", path.display()))
}

/// Reads the input for `day`, using the example input if the program was run
/// with `example` or `-e` (e.g. `cargo run --bin day01 -- -e`).
pub fn input(day: u8) -> String {
    let example = env::args().skip(1).any(|a| a == "example" || a == "-e");
    read(day, example)
}

# Advent of Code 2026 (Rust)

Each day is its own binary in `src/bin/dayNN.rs`. Puzzle inputs go in `inputs/dayNN.txt`, and the example from the puzzle text goes in `inputs/dayNN-example.txt`.

```powershell
./new-day.ps1 2                # create src/bin/day02.rs and empty input files
cargo run --bin day02          # run on the real input
cargo run --bin day02 -- -e    # run on the example input
cargo test --bin day02         # check both parts against the example answers
cargo run --release --bin day02  # optimized build, for slow solutions
```

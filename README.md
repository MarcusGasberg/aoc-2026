# aoc-2026

Advent of Code 2026, in Rust. No dependencies.

## Run

```sh
cargo run -- 1              # day 1, both parts
cargo run -- 1 --part 2     # just part 2
cargo run -- 1 --example    # use inputs/day01.example.txt (the sample puzzle data)
cargo run -- all            # every implemented day
cargo run --release -- 1    # optimized build, for slow days
```

Puzzle input goes in `inputs/dayNN.txt`, the sample input in
`inputs/dayNN.example.txt`. Both are read relative to the crate root, so you can
run cargo from anywhere.

## Layout

```
src/main.rs          runner: argument parsing, input loading, timing
src/days/mod.rs      day registry (add new days here)
src/days/day01.rs    day 1
src/days/parse.rs    shared parsing helpers (lines, integers, blocks, Grid)
src/days/template.rs copy this for a new day
inputs/              puzzle inputs
```

## Adding a day

```sh
scripts/new-day.sh 5
```

That copies the template, registers the module, and creates the input files.
Then fill in `part1` / `part2` in `src/days/day05.rs` and paste the input into
`inputs/day05.txt`.

Each part receives the raw input and returns a `String`:

```rust
pub fn part1(input: &str) -> String {
    let values = lines::<i64>(input);
    values.iter().sum::<i64>().to_string()
}
```

Add `#[test]` cases against the example input as you go — `cargo test` runs them.

//! One module per puzzle day.
//!
//! Adding a new day:
//!   1. create `src/days/dayNN.rs` from `src/days/template.rs`
//!   2. add `pub mod dayNN;` below
//!   3. add a `Day { day: NN, .. }` entry in [`all`]
//!   4. drop the input into `inputs/dayNN.txt`

pub mod day01;
pub mod parse;
pub mod template;

/// A solver takes the raw puzzle input and returns the answer.
///
/// Returning `String` keeps the runner generic; convert with `to_string()`.
pub type Solver = fn(&str) -> String;

pub struct Day {
    pub day: u32,
    pub part1: Solver,
    pub part2: Solver,
}

/// Every implemented day, in order.
pub fn all() -> Vec<Day> {
    vec![Day {
        day: 1,
        part1: day01::part1,
        part2: day01::part2,
    }]
}

//! Copy me into `src/days/dayNN.rs` when a new day unlocks.
#![allow(dead_code)]

use crate::days::parse::lines;

pub fn part1(input: &str) -> String {
    let values = lines::<i64>(input);
    todo!("part 1: {} values", values.len())
}

pub fn part2(input: &str) -> String {
    let values = lines::<i64>(input);
    todo!("part 2: {} values", values.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "example input here";

    #[test]
    #[ignore = "fill in the example input and expected answers first"]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "TODO");
    }

    #[test]
    #[ignore = "fill in the example input and expected answers first"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "TODO");
    }
}

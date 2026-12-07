//! Day 1.
//!
//! This is scaffolding that runs end-to-end: replace the bodies of `part1` and
//! `part2` with the real puzzle logic (and update the test expectations).

use crate::days::parse::lines;

pub fn part1(input: &str) -> String {
    let values = lines::<i64>(input);
    let answer: i64 = values.iter().sum();
    answer.to_string()
}

pub fn part2(input: &str) -> String {
    let values = lines::<i64>(input);
    let answer = values.len();
    answer.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day01.example.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "2256");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "10");
    }
}

//! Day 1.
//!
//! This is scaffolding that runs end-to-end: replace the bodies of `part1` and
//! `part2` with the real puzzle logic (and update the test expectations).

use std::collections::HashMap;

use crate::days::parse::{integers, lines};

pub fn part1(input: &str) -> String {
    let values = integers::<i64>(input);
    let mut ids = HashMap::new();
    values.iter().for_each(|id| {
        if let Some(existing) = ids.get_mut(&id) {
            *existing += 1;
        } else {
            ids.insert(id, 1);
        }
    });

    let mut x: Vec<_> = ids.iter().collect();
    x.sort_by(|x, y| y.1.cmp(x.1));

    let answer = x.iter().take(3).fold(1, |acc, (x, _)| acc * (***x));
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

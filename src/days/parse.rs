//! Small parsing helpers shared by the day modules.
#![allow(dead_code)]

use std::str::FromStr;

/// Trimmed, non-empty lines.
pub fn lines_raw(input: &str) -> Vec<&str> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

/// Every line parsed into `T`.
///
/// Panics with the offending line if parsing fails — AoC inputs are well-formed,
/// so a panic here means the wrong input file was used.
pub fn lines<T: FromStr>(input: &str) -> Vec<T>
where
    T::Err: std::fmt::Debug,
{
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.parse::<T>()
                .unwrap_or_else(|err| panic!("cannot parse `{line}`: {err:?}"))
        })
        .collect()
}

/// All integers found anywhere in the input, e.g. `"a 1, -2"` -> `[1, -2]`.
pub fn integers<T: FromStr>(input: &str) -> Vec<T>
where
    T::Err: std::fmt::Debug,
{
    let mut out = Vec::new();
    let mut current = String::new();

    for ch in input.chars() {
        if ch.is_ascii_digit() || (ch == '-' && current.is_empty()) {
            current.push(ch);
        } else if !current.is_empty() {
            if current != "-" {
                out.push(
                    current
                        .parse::<T>()
                        .unwrap_or_else(|err| panic!("cannot parse `{current}`: {err:?}")),
                );
            }
            current.clear();
        }
    }

    if !current.is_empty() && current != "-" {
        out.push(
            current
                .parse::<T>()
                .unwrap_or_else(|err| panic!("cannot parse `{current}`: {err:?}")),
        );
    }

    out
}

/// Groups non-empty whitespace-separated blocks (paragraph-style input).
pub fn blocks(input: &str) -> Vec<Vec<&str>> {
    input
        .trim()
        .split("\n\n")
        .map(|block| {
            block
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect()
        })
        .filter(|block: &Vec<&str>| !block.is_empty())
        .collect()
}

/// A rectangular character grid, indexed as `grid[y][x]`.
pub struct Grid {
    pub width: usize,
    pub height: usize,
    cells: Vec<char>,
}

impl Grid {
    pub fn parse(input: &str) -> Self {
        let rows: Vec<&str> = input
            .lines()
            .map(str::trim_end)
            .filter(|l| !l.is_empty())
            .collect();
        let width = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
        assert!(
            rows.iter().all(|r| r.chars().count() == width),
            "grid rows have differing lengths"
        );
        Self {
            width,
            height: rows.len(),
            cells: rows.iter().flat_map(|r| r.chars()).collect(),
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<char> {
        if x < self.width && y < self.height {
            Some(self.cells[y * self.width + x])
        } else {
            None
        }
    }

    /// Orthogonal neighbours as `(x, y)` pairs, skipping out-of-bounds.
    pub fn neighbors4(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
        let mut out = Vec::with_capacity(4);
        if x > 0 {
            out.push((x - 1, y));
        }
        if y > 0 {
            out.push((x, y - 1));
        }
        if x + 1 < self.width {
            out.push((x + 1, y));
        }
        if y + 1 < self.height {
            out.push((x, y + 1));
        }
        out
    }

    /// Iterate every cell with its coordinates.
    pub fn iter(&self) -> impl Iterator<Item = (usize, usize, char)> + '_ {
        self.cells
            .iter()
            .enumerate()
            .map(move |(i, &ch)| (i % self.width, i / self.width, ch))
    }
}

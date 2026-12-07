mod days;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use days::Day;

const INPUT_DIR: &str = "inputs";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut day_arg: Option<String> = None;
    let mut part: Option<u8> = None;
    let mut example = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" | "help" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            "-e" | "--example" => example = true,
            "-p" | "--part" => match args.next().as_deref().map(str::parse::<u8>) {
                Some(Ok(p @ (1 | 2))) => part = Some(p),
                _ => {
                    eprintln!("error: --part expects 1 or 2");
                    return ExitCode::FAILURE;
                }
            },
            other => {
                if day_arg.is_some() {
                    eprintln!("error: unexpected argument `{other}`");
                    return ExitCode::FAILURE;
                }
                day_arg = Some(other.to_string());
            }
        }
    }

    let Some(day_arg) = day_arg else {
        print_usage();
        return ExitCode::FAILURE;
    };

    let selected: Vec<Day> = if day_arg.eq_ignore_ascii_case("all") {
        days::all()
    } else {
        match day_arg.parse::<u32>() {
            Ok(n) => match days::all().into_iter().find(|d| d.day == n) {
                Some(day) => vec![day],
                None => {
                    eprintln!("error: day {n} is not implemented yet (see src/days/mod.rs)");
                    return ExitCode::FAILURE;
                }
            },
            Err(_) => {
                eprintln!("error: `{day_arg}` is not a day number (try `1`, `25`, or `all`)");
                return ExitCode::FAILURE;
            }
        }
    };

    for day in selected {
        let input = match load_input(day.day, example) {
            Ok(input) => input,
            Err(err) => {
                eprintln!("error: could not read input for day {}: {err}", day.day);
                eprintln!(
                    "hint: put the puzzle input in {INPUT_DIR}/day{:02}.txt",
                    day.day
                );
                return ExitCode::FAILURE;
            }
        };

        for p in [1u8, 2u8] {
            if part.is_some_and(|wanted| wanted != p) {
                continue;
            }

            let solver = if p == 1 { day.part1 } else { day.part2 };
            let start = Instant::now();
            let answer = solver(&input);
            let elapsed = start.elapsed();

            println!(
                "Day {:02} · Part {p} · {answer}  ({:.2?})",
                day.day, elapsed
            );
        }
    }

    ExitCode::SUCCESS
}

fn load_input(day: u32, example: bool) -> std::io::Result<String> {
    let suffix = if example { ".example.txt" } else { ".txt" };
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push(INPUT_DIR);
    path.push(format!("day{day:02}{suffix}"));
    std::fs::read_to_string(path)
}

fn print_usage() {
    println!(
        "\
aoc-2026 — Advent of Code runner

Usage:
  cargo run -- <day> [options]
  cargo run -- all [options]

Days:
  {list}

Options:
  -e, --example       use {INPUT_DIR}/dayNN.example.txt instead of the real input
  -p, --part <1|2>    run only one part (default: both)
  -h, --help          show this message

Examples:
  cargo run -- 1
  cargo run -- 1 --part 2
  cargo run -- 1 --example
  cargo run -- all
",
        list = days::all()
            .iter()
            .map(|d| format!("{:02}", d.day))
            .collect::<Vec<_>>()
            .join(", ")
    );
}

use std::{fs, path::PathBuf};

use clap::{ArgAction, Parser, Subcommand, ValueHint};

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;
mod day10;
mod day11;
mod day12;

#[derive(Parser, Debug)]
#[command(version, about = "rsahwe aoc 2026 solutions")]
struct Cli {
    #[arg(value_hint = ValueHint::FilePath)]
    input: PathBuf,
    #[command(subcommand)]
    day: Days,
}

#[derive(Subcommand, Clone, Debug)]
enum Days {
    Day1 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day2 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day3 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day4 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day5 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day6 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day7 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day8 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day9 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day10 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day11 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    },
    Day12 {
        #[arg(action = ArgAction::Set)]
        star2: bool,
    }
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let input = fs::read_to_string(cli.input)?;

    match cli.day {
        Days::Day1 { star2: false } => day1::star1(&input),
        Days::Day1 { star2: true } => day1::star2(&input),
        Days::Day2 { star2: false } => day2::star1(&input),
        Days::Day2 { star2: true } => day2::star2(&input),
        Days::Day3 { star2: false } => day3::star1(&input),
        Days::Day3 { star2: true } => day3::star2(&input),
        Days::Day4 { star2: false } => day4::star1(&input),
        Days::Day4 { star2: true } => day4::star2(&input),
        Days::Day5 { star2: false } => day5::star1(&input),
        Days::Day5 { star2: true } => day5::star2(&input),
        Days::Day6 { star2: false } => day6::star1(&input),
        Days::Day6 { star2: true } => day6::star2(&input),
        Days::Day7 { star2: false } => day7::star1(&input),
        Days::Day7 { star2: true } => day7::star2(&input),
        Days::Day8 { star2: false } => day8::star1(&input),
        Days::Day8 { star2: true } => day8::star2(&input),
        Days::Day9 { star2: false } => day9::star1(&input),
        Days::Day9 { star2: true } => day9::star2(&input),
        Days::Day10 { star2: false } => day10::star1(&input),
        Days::Day10 { star2: true } => day10::star2(&input),
        Days::Day11 { star2: false } => day11::star1(&input),
        Days::Day11 { star2: true } => day11::star2(&input),
        Days::Day12 { star2: false } => day12::star1(&input),
        Days::Day12 { star2: true } => day12::star2(&input),
    }
}

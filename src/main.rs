use std::{fs, path::PathBuf};

use clap::{ArgAction, Parser, Subcommand, ValueHint};

mod day1;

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
    }
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let input = fs::read_to_string(cli.input)?;

    match cli.day {
        Days::Day1 { star2: false } => day1::star1(&input),
        Days::Day1 { star2: true } => day1::star2(&input),
    }
}

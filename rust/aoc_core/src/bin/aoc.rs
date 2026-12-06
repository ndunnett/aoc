use std::{
    env, fs,
    io::{self, Write},
    process,
};

use clap::Parser;

use aoc_core::{AOC_URL, delete_cached_input, open_input};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Year of the puzzle to select
    #[arg(short, long, value_parser = clap::value_parser!(u16).range(2000..3000))]
    year: u16,

    /// Day of the puzzle to select
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,

    /// Part of the puzzle to select (omit to run all parts)
    #[arg(short, long, requires = "exec", value_parser = clap::value_parser!(u8).range(1..=2))]
    part: Option<u8>,

    /// Run the selected puzzle (default if no other options are provided)
    #[arg(short, long, group = "exec")]
    run: bool,

    /// Run setup and each selected part only once without timing
    #[arg(short, long, requires = "exec", conflicts_with_all = ["test", "new"])]
    fast: bool,

    /// Run in release mode
    #[arg(long, requires = "exec")]
    release: bool,

    /// Run tests for the selected puzzle
    #[arg(short, long, group = "exec")]
    test: bool,

    /// Print the selected puzzle input
    #[arg(short, long)]
    input: bool,

    /// Start new puzzle from template
    #[arg(short, long, group = "exec")]
    new: bool,

    /// Force redownloading the input and overwrite the cached file
    #[arg(long)]
    no_cache: bool,

    /// Open the selected puzzle page in browser
    #[arg(short, long)]
    open: bool,
}

fn main() -> ! {
    match cli() {
        Ok(_) => std::process::exit(0),
        Err(e) => {
            eprintln!("{e:#}");
            std::process::exit(1)
        }
    }
}

fn cli() -> anyhow::Result<()> {
    let cli = Cli::parse();

    if cli.no_cache {
        delete_cached_input(cli.year, cli.day)?;
    }

    if cli.run || cli.test || (!cli.new && !cli.input && !cli.open) {
        run(&cli)?;
    }

    if cli.new {
        make_new(cli.year, cli.day)?;
    }

    if cli.input {
        io::copy(
            &mut open_input(cli.year, cli.day)?,
            &mut io::stdout().lock(),
        )?;
    }

    if cli.open {
        let url = format!("{AOC_URL}/{}/day/{}", cli.year, cli.day);
        webbrowser::open(&url)?;
    }

    Ok(())
}

fn run(cli: &Cli) -> anyhow::Result<()> {
    let action = if cli.test { "test" } else { "run" };
    let mut cargo = process::Command::new("cargo");

    cargo.args([
        action,
        "--package",
        &format!("aoc-{}", cli.year),
        "--bin",
        &format!("day{:02}", cli.day),
    ]);

    if cli.release {
        cargo.arg("--release");
    }

    cargo.arg("--");
    if cli.test {
        cargo.arg("--no-capture");
    } else {
        cargo.stdin(open_input(cli.year, cli.day)?);
        if cli.fast {
            cargo.arg("--fast");
        }
        if let Some(part) = cli.part {
            cargo.arg(format!("--part{part}"));
        } else {
            cargo.args(["--part1", "--part2"]);
        }
    }

    let status = cargo.status()?;
    anyhow::ensure!(status.success(), "cargo {action} failed ({status})");
    Ok(())
}

fn make_new(year: u16, day: u8) -> anyhow::Result<()> {
    let cwd = env::current_dir()?;
    let directory = cwd.join(format!("{year}/src/bin"));

    if !directory.is_dir() {
        fs::create_dir(&directory)?;
    }

    let path = directory.join(format!("day{day:02}.rs"));

    if path.exists() {
        let timestamp = chrono::Local::now().format("%F_%H.%M.%S");
        let backup_path = directory.join(format!("day{day:02}_{timestamp}.rs"));
        fs::copy(&path, backup_path)?;
    }

    let bytes = include_bytes!("../template.rs");
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;

    Ok(())
}

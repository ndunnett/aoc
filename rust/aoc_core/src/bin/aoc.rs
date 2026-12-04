use std::{
    env, fs,
    io::{self, BufReader, Write},
    process::{self, Stdio},
    time::Duration,
};

use anyhow::Context;
use clap::Parser;
use colored::Colorize;

use aoc::protocol::RunEvent;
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

    if cli.run || (!cli.test && !cli.new && !cli.input && !cli.open) {
        run(cli.year, cli.day, cli.part, cli.release, false)?;
    }

    if cli.test {
        run(cli.year, cli.day, cli.part, cli.release, true)?;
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

fn run(year: u16, day: u8, part: Option<u8>, release: bool, test: bool) -> anyhow::Result<()> {
    let action = if test { "test" } else { "run" };
    let mut cargo = process::Command::new("cargo");

    cargo.args([
        action,
        "--package",
        &format!("aoc-{year}"),
        "--bin",
        &format!("day{day:02}"),
    ]);

    if release {
        cargo.arg("--release");
    }

    let status = if test {
        cargo.status()?
    } else {
        cargo.arg("--");

        if let Some(part) = part {
            cargo.arg(format!("--part{part}"));
        } else {
            cargo.args(["--part1", "--part2"]);
        }

        let mut child = cargo
            .stdin(open_input(year, day)?)
            .stdout(Stdio::piped())
            .spawn()?;

        let output = BufReader::new(child.stdout.take().expect("stdout was piped"));
        let report = RunEvent::read(output)
            .try_for_each(|event| print_result(event.context("invalid solution output")?));
        let status = child.wait()?;
        report?;
        status
    };

    anyhow::ensure!(status.success(), "cargo {action} failed ({status})");
    Ok(())
}

fn print_result(event: RunEvent) -> anyhow::Result<()> {
    match event {
        RunEvent::Part {
            part,
            answer,
            duration,
        } => println!(
            "Part {part} answer: {} {}",
            answer.bold().bright_blue(),
            format!("({})", format_time(duration)?).dimmed()
        ),
        RunEvent::Summary { build, total } => println!(
            "{}",
            format!(
                "Build: {}  Total: {}",
                format_time(build)?,
                format_time(total)?
            )
            .dimmed()
        ),
    }
    Ok(())
}

fn format_time(time: Duration) -> anyhow::Result<String> {
    if time.is_zero() {
        return Ok("0 ns".into());
    }

    let s = format!("{time:#?}");
    let number = s
        .chars()
        .take_while(|c| c.is_ascii_digit() || c == &'.')
        .collect::<String>()
        .parse::<f64>()?;
    let shift = 10_f64.powi(4 - number.abs().log10().ceil() as i32);
    let rounded = (number * shift).round() / shift;
    let unit = s.chars().filter(|c| c.is_alphabetic()).collect::<String>();
    Ok(format!("{rounded} {unit}"))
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

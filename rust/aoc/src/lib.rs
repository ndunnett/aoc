#![feature(const_trait_impl)]
#![feature(generic_const_exprs)]
#![feature(impl_trait_in_assoc_type)]
#![allow(incomplete_features)]

pub use std::{
    collections::{HashMap, HashSet},
    fmt,
    sync::OnceLock,
};

pub type ParseIntResult<T> = Result<T, std::num::ParseIntError>;
pub type ParseFloatResult<T> = Result<T, std::num::ParseFloatError>;

pub use anyhow::{Error, anyhow};
pub use itertools::{self, Itertools};
pub use rayon::prelude::*;
pub use regex::{self, Regex};
pub use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet, FxHasher};

pub type Anyhow<T> = anyhow::Result<T>;

pub mod utility;
pub use crate::utility::{
    BitSet, ByteParser, GenericPoint, KeyMap, MicroVec, NumberParser, NumberParserSigned,
    Usizeable, microvec,
};

pub trait Solver
where
    Self: std::marker::Sized + Clone,
{
    fn new(input: &str) -> Anyhow<Self>;
    fn part1(&mut self) -> Anyhow<impl fmt::Display>;
    fn part2(&mut self) -> Anyhow<impl fmt::Display>;
}

pub mod __runner {
    use std::{
        hint::black_box,
        io::{self, Write},
        time::{Duration, Instant},
    };

    use colored::Colorize;
    pub use pastey::paste;

    struct FormattedDuration(Duration);

    impl std::fmt::Display for FormattedDuration {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let (value, unit) = if self.0 < std::time::Duration::from_micros(1) {
                (self.0.as_nanos() * 1_000_000, "ns")
            } else if self.0 < std::time::Duration::from_millis(1) {
                (self.0.as_nanos() * 1_000, "µs")
            } else if self.0 < std::time::Duration::from_secs(1) {
                (self.0.as_nanos(), "ms")
            } else {
                (self.0.as_nanos() / 1000, "s")
            };

            let whole = value / 1_000_000;

            let rounded = if whole < 1 {
                (value as f64 / 100.0).round() / 10_000.0
            } else if whole < 10 {
                (value as f64 / 1000.0).round() / 1000.0
            } else if whole < 100 {
                (value as f64 / 10_000.0).round() / 100.0
            } else if whole < 1000 {
                (value as f64 / 100_000.0).round() / 10.0
            } else {
                (value as f64 / 1_000_000.0).round()
            };

            write!(f, "{rounded} {unit}")
        }
    }

    pub fn print_part(part: u8, answer: &str) -> super::Anyhow<()> {
        println!("Part {part} answer: {}", answer.bold().bright_blue());
        Ok(())
    }

    pub fn print_summary(
        build: Duration,
        part1: Option<Duration>,
        part2: Option<Duration>,
    ) -> super::Anyhow<()> {
        let mut output = format!("Build: {}", FormattedDuration(build));
        let mut total = build;

        if let Some(part1) = part1 {
            output += &format!("    Part 1: {}", FormattedDuration(part1));
            total += part1;
        }

        if let Some(part2) = part2 {
            output += &format!("    Part 2: {}", FormattedDuration(part2));
            total += part2;
        }

        output += &format!("    Total: {}", FormattedDuration(total));
        println!("{}", output.dimmed());
        Ok(())
    }

    const RUN_TIME: Duration = Duration::from_secs(2);
    const SAMPLE_TIME: Duration = Duration::from_millis(100);
    const MAX_BATCH: usize = 64;

    pub fn bench<T>(mut setup: impl FnMut() -> T, mut run: impl FnMut(&mut T)) -> Duration {
        _ = io::stdout().flush();
        let _quiet = gag::Gag::stdout();
        let mut inputs = Vec::new();

        let duration = sample(RUN_TIME, |count| {
            inputs.resize_with(count, &mut setup);
            let start = Instant::now();

            for input in &mut inputs {
                run(black_box(input));
            }

            let elapsed = start.elapsed();
            inputs.clear();
            elapsed
        });

        _ = io::stdout().flush();
        duration
    }

    fn sample(budget: Duration, mut measure_batch: impl FnMut(usize) -> Duration) -> Duration {
        let mut now = Instant::now();
        let deadline = now + budget;
        let mut batch = 1;
        let mut samples = Vec::new();

        loop {
            let window_end = (now + SAMPLE_TIME).min(deadline);
            let mut timed = Duration::ZERO;
            let mut calls = 0_u64;

            loop {
                timed += measure_batch(batch);
                calls += batch as u64;
                let end = Instant::now();
                let wall = end - now;
                now = end;

                if wall < Duration::from_micros(100) {
                    batch = (batch * 2).min(MAX_BATCH);
                } else if wall > Duration::from_millis(1) {
                    batch = (batch / 2).max(1);
                }

                if now >= window_end {
                    break;
                }
            }

            samples.push(timed.div_f64(calls as f64));

            if now >= deadline {
                break;
            }
        }

        let warmup = samples.len() / 2;
        let measured = &mut samples[warmup..];
        measured.sort_unstable();
        measured[measured.len() / 2]
    }
}

/// Generates a main function for the runner to call and includes commonly used imports.
///
/// Standard library imports:
/// ```
/// pub use std::{
///     collections::{HashMap, HashSet},
///     fmt,
///     sync::OnceLock,
/// };
/// ```
///
/// Third party imports:
/// ```
/// pub use anyhow::{anyhow, Error};
/// pub use itertools::{self, Itertools};
/// pub use rayon::prelude::*;
/// pub use regex::{self, Regex};
/// pub use rustc_hash::{FxHashMap, FxHashSet, FxHasher, FxBuildHasher};
/// ```
///
/// Type definitions:
/// ```
/// pub type ParseIntResult<T> = Result<T, std::num::ParseIntError>;
/// pub type ParseFloatResult<T> = Result<T, std::num::ParseFloatError>;
/// pub type Anyhow<T> = anyhow::Result<T>;
/// ```
///
/// Utility library imports:
/// ```
/// pub use aoc::utility::{
///     BitSet, ByteParser, GenericPoint, KeyMap, MicroVec, NumberParser, NumberParserSigned,
///     Usizeable, microvec,
/// };
/// ```
#[macro_export]
macro_rules! solution {
    () => {
        $crate::solution!(1, 2);
    };
    ($($part:tt),+) => {
        use $crate::*;

        fn main() -> Anyhow<()> {
            __runner::paste! {
                let input = std::io::read_to_string(std::io::stdin().lock())?;
                let fast = std::env::args().skip(1).any(|arg| arg == "--fast");
                let solution = Solution::new(&input)?;

                for arg in std::env::args() {
                    match arg.as_str() {
                        $(
                            concat!("--part", stringify!($part)) => {
                                let mut temp_sol = solution.clone();
                                let answer = temp_sol.[<part$part>]()?;
                                __runner::print_part($part, &answer.to_string())?;
                            }
                        )+
                        _ => {},
                    }
                }

                if fast {
                    return Ok(());
                }

                let build_bench = __runner::bench(|| input.as_str(), |input| {
                    _ = std::hint::black_box(Solution::new(input));
                });

                let mut part_bench = [None; 2];

                for arg in std::env::args() {
                    match arg.as_str() {
                        $(
                            concat!("--part", stringify!($part)) => {
                                part_bench[$part - 1] = Some(__runner::bench(|| solution.clone(), |temp_sol| {
                                    _ = std::hint::black_box(temp_sol.[<part$part>]());
                                }));
                            }
                        )+
                        _ => {},
                    }
                }

                __runner::print_summary(build_bench, part_bench[0], part_bench[1])?;
                Ok(())
            }
        }
    };
}

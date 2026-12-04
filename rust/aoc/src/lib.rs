#![feature(const_trait_impl)]
#![feature(generic_const_exprs)]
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

pub mod protocol;
pub mod utility;
pub use crate::utility::{
    GenericPoint, KeyMap, MicroVec, NumberParser, NumberParserSigned, microvec,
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
    pub use pastey::paste;

    pub fn generalise_durations(durations: &[std::time::Duration]) -> std::time::Duration {
        let partition = &durations[durations.len() / 4..];

        partition
            .iter()
            .sum::<std::time::Duration>()
            .div_f64(partition.len() as f64)
    }

    pub const RUN_TIME: std::time::Duration = std::time::Duration::from_millis(1000);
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
/// pub use crate::utility::{
///     GenericPoint, KeyMap, MicroVec, NumberParser, NumberParserSigned, microvec,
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

                let now = std::time::Instant::now();
                let mut solution = Solution::new(&input)?;
                let mut build_durations = vec![now.elapsed()];

                while now.elapsed() < __runner::RUN_TIME {
                    let now = std::time::Instant::now();
                    solution = Solution::new(&input)?;
                    build_durations.push(now.elapsed());
                }

                let build_duration = __runner::generalise_durations(&build_durations);
                let mut total_duration = build_duration;

                for arg in std::env::args() {
                    match arg.as_str() {
                        $(
                            concat!("--part", stringify!($part)) => {
                                let mut temp_sol = solution.clone();
                                let now = std::time::Instant::now();
                                let answer = temp_sol.[<part$part>]()?.to_string();
                                let mut solution_durations = vec![now.elapsed()];

                                while now.elapsed() < __runner::RUN_TIME {
                                    let mut temp_sol = solution.clone();
                                    let now = std::time::Instant::now();
                                    let next_answer = temp_sol.[<part$part>]()?;
                                    solution_durations.push(now.elapsed());

                                    if next_answer.to_string() != answer {
                                        return Err(anyhow!("inconsistent result"));
                                    }
                                }

                                let solution_duration = __runner::generalise_durations(&solution_durations);
                                total_duration += solution_duration;

                                $crate::protocol::RunEvent::Part {
                                    part: $part,
                                    answer,
                                    duration: solution_duration,
                                }.emit()?;
                            }
                        )+
                        _ => {},
                    }
                }

                $crate::protocol::RunEvent::Summary {
                    build: build_duration,
                    total: total_duration,
                }.emit()?;

                Ok(())
            }
        }
    };
}

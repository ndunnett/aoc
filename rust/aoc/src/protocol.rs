use std::{
    io::{self, BufRead, Write},
    time::Duration,
};

use serde::{Deserialize, Serialize};

/// A day binary writes one JSON record per completed part, then a timing summary.
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RunEvent {
    Part {
        part: u8,
        answer: String,
        duration: Duration,
    },
    Summary {
        build: Duration,
        total: Duration,
    },
}

impl RunEvent {
    pub fn emit(&self) -> io::Result<()> {
        let mut out = io::stdout().lock();
        serde_json::to_writer(&mut out, self)?;
        writeln!(out)
    }

    pub fn read(input: impl BufRead) -> impl Iterator<Item = serde_json::Result<Self>> {
        serde_json::Deserializer::from_reader(input).into_iter()
    }
}

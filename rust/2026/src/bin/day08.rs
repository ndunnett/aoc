use std::fmt::Write;

type Phrase = MicroVec<u8, 16, u8>;

const PREFIX_LEN: usize = 256;
const SEED_SIZES: usize = Phrase::new().capacity() + 1;

const PREFIX: [[u8; PREFIX_LEN]; SEED_SIZES] = {
    let mut rows = [[0; PREFIX_LEN]; SEED_SIZES];
    let mut len = 1;

    while len < SEED_SIZES {
        let mut pos = 0;

        while pos < PREFIX_LEN {
            rows[len][pos] = if pos < len {
                pos as u8
            } else {
                let (n, j) = block_position(pos - len);
                rows[len][2 * n - 2 - j]
            };

            pos += 1;
        }

        len += 1;
    }

    rows
};

const fn block_position(q: usize) -> (usize, usize) {
    let n = (8 * q + 1).isqrt().div_ceil(2);
    (n, q - n * (n - 1) / 2)
}

fn consume_bytes(bytes: &mut &[u8], pattern: &[u8]) {
    if let Some(rest) = bytes.strip_prefix(pattern) {
        *bytes = rest;
    }
}

const fn read_number(bytes: &mut &[u8]) -> usize {
    let mut x = 0;

    while let Some((&byte, rest)) = bytes.split_first() {
        if !byte.is_ascii_digit() {
            break;
        }

        x = x * 10 + (byte - b'0') as usize;
        *bytes = rest;
    }

    x
}

const fn read_phrase(bytes: &mut &[u8]) -> Phrase {
    let mut phrase = Phrase::new();

    while let Some((&byte, rest)) = bytes.split_first() {
        if !byte.is_ascii_alphabetic() {
            break;
        }

        phrase.push(byte);
        *bytes = rest;
    }

    phrase
}

struct Answer(Phrase);

impl std::fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        for &byte in &self.0 {
            f.write_char(byte as char)?;
        }

        Ok(())
    }
}

#[derive(Clone, Debug)]
struct Solution {
    seed: Phrase,
    start: usize,
    length: usize,
}

impl Solution {
    fn solve<const OFFSET: usize>(&self) -> Answer {
        let first = self.start - 1 + OFFSET;
        let seed = self.seed.as_slice();
        let prefix = &PREFIX[seed.len()];
        let mut answer = Phrase::new();

        while answer.len() < self.length {
            let mut pos = first + answer.len();
            let mut count = self.length - answer.len();
            let mut reversed = false;

            while pos >= PREFIX_LEN {
                let (n, j) = block_position(pos - seed.len());
                count = count.min(if reversed { j + 1 } else { n - j });
                pos = 2 * n - 2 - j;
                reversed = !reversed;
            }

            if reversed {
                for &idx in prefix[..=pos].iter().rev().take(count) {
                    answer.push(seed[idx as usize]);
                }
            } else {
                for &idx in prefix[pos..].iter().take(count) {
                    answer.push(seed[idx as usize]);
                }
            }
        }

        Answer(answer)
    }
}

impl Solver for Solution {
    fn new(input: &str) -> Anyhow<Self> {
        let mut bytes = input.as_bytes();
        consume_bytes(&mut bytes, b"Seed: ");
        let seed = read_phrase(&mut bytes);
        consume_bytes(&mut bytes, b"\nPassword start: ");
        let start = read_number(&mut bytes);
        consume_bytes(&mut bytes, b"\nPassword length: ");
        let length = read_number(&mut bytes);

        Ok(Self {
            seed,
            start,
            length,
        })
    }

    fn part1(&mut self) -> Anyhow<impl fmt::Display> {
        Ok(self.solve::<0>())
    }

    fn part2(&mut self) -> Anyhow<impl fmt::Display> {
        Ok(self.solve::<100_000_000_000_000>())
    }
}

aoc::solution!();

#[cfg(test)]
mod test {
    use super::{Solution, Solver};

    const INPUT: &str = r"Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_part1() {
        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "dceacbed");
    }

    #[test]
    fn test_part2() {
        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "edebcaac");
    }
}

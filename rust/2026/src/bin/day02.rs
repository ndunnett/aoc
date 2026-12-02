#[derive(Clone, Copy)]
#[repr(u8)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Colour {
    const STRIDE: u16 = 6;

    fn distance(self, other: Self) -> u16 {
        let a = self as u16;
        let b = other as u16;
        u16::from(a >= b) * Self::STRIDE + b - a
    }
}

#[derive(Clone)]
struct Solution {
    program: Vec<Colour>,
}

impl Solver for Solution {
    fn new(input: &str) -> Anyhow<Self> {
        Ok(Self {
            program: input
                .trim_ascii()
                .bytes()
                .map(|byte| {
                    let value = u8::from(byte == b'o')
                        + u8::from(byte == b'y') * 2
                        + u8::from(byte == b'g') * 3
                        + u8::from(byte == b'b') * 4
                        + u8::from(byte == b'v') * 5;

                    match value {
                        0 => Colour::Red,
                        1 => Colour::Orange,
                        2 => Colour::Yellow,
                        3 => Colour::Green,
                        4 => Colour::Blue,
                        5 => Colour::Violet,
                        _ => unreachable!(),
                    }
                })
                .collect(),
        })
    }

    fn part1(&mut self) -> Anyhow<impl fmt::Display> {
        let mut distance = 0;
        let mut colour = Colour::Red;

        for &next_colour in &self.program {
            distance += colour.distance(next_colour);
            colour = next_colour;
        }

        Ok(distance)
    }

    fn part2(&mut self) -> Anyhow<impl fmt::Display> {
        let mut counts = [0; Colour::STRIDE as usize];

        for &colour in &self.program {
            counts[colour as usize] += 1;
        }

        let mut distance = counts[0] * Colour::STRIDE;
        let mut last_colour = Colour::Red;

        for colour in [
            Colour::Violet,
            Colour::Blue,
            Colour::Green,
            Colour::Yellow,
            Colour::Orange,
        ] {
            let count = counts[colour as usize];

            if count > 0 {
                distance += (count - 1) * Colour::STRIDE + last_colour.distance(colour);
                last_colour = colour;
            }
        }

        Ok(distance)
    }
}

aoc::solution!();

#[cfg(test)]
mod test {
    use super::{Solution, Solver};

    #[test]
    fn test_part1_1() {
        let mut solution = Solution::new("roygbv").unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "11");
    }

    #[test]
    fn test_part1_2() {
        let mut solution = Solution::new("vbgyor").unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "30");
    }

    #[test]
    fn test_part1_3() {
        let mut solution = Solution::new("vvvvvv").unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "35");
    }

    #[test]
    fn test_part2_1() {
        let mut solution = Solution::new("vrvbvg").unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "33");
    }

    #[test]
    fn test_part2_2() {
        let mut solution = Solution::new("groovyyoyo").unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "55");
    }

    #[test]
    fn test_part2_3() {
        let mut solution = Solution::new("roygbvroygbvroygbv").unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "103");
    }
}

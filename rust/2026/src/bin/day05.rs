use std::collections::VecDeque;

const MAX_VALUE: u32 = 9999;
const ELEMENT_SIZE: usize = usize::BITS as usize;
const ELEMENTS: usize = (MAX_VALUE as usize).div_ceil(ELEMENT_SIZE);

#[derive(Clone, Copy, Debug)]
struct NumberSet {
    elements: [usize; ELEMENTS],
}

impl NumberSet {
    const EMPTY: Self = Self { elements: [0; _] };

    fn insert(&mut self, number: u32) -> bool {
        let number = number as usize;
        let i = number % ELEMENT_SIZE;
        let mask = 1 << i;
        let element = (number - i) / ELEMENT_SIZE;
        let was_not_set = self.elements[element] & mask == 0;
        self.elements[element] |= mask;
        was_not_set
    }
}

fn get_single_digit(s: &str) -> Option<u8> {
    let bytes = s.as_bytes();

    if bytes.len() == 1 && bytes[0].is_ascii_digit() {
        Some(bytes[0] - b'0')
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Push(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn parse(s: &str) -> Option<Self> {
        let inner = s.strip_circumfix("[", "]")?;

        if inner == "oct" {
            Some(Self::Octal)
        } else if inner == "bksp" {
            Some(Self::Backspace)
        } else if let Ok(number) = inner.parse::<u8>() {
            Some(Self::Push(number))
        } else if let Some(stripped) = inner.strip_prefix('*')
            && let Some(digit) = get_single_digit(stripped)
        {
            Some(Self::Multiply(digit))
        } else if let Some(stripped) = inner.strip_prefix('/')
            && let Some(digit) = get_single_digit(stripped)
        {
            Some(Self::Divide(digit))
        } else if let Some((left, right)) = inner.split_once("->")
            && let Some(a) = get_single_digit(left)
            && let Some(b) = get_single_digit(right)
        {
            Some(Self::Replace(a, b))
        } else {
            None
        }
    }

    fn press(self, state: u32) -> u32 {
        match self {
            Self::Push(n) => state * 10 + n as u32,
            Self::Multiply(n) => state * n as u32,
            Self::Divide(n) => state / n as u32,
            Self::Replace(a, b) => {
                let mut remaining = state;
                let mut result = 0;
                let mut place = 1;

                loop {
                    let digit = (remaining % 10) as u8;
                    let replaced = u8::from(digit == a) * b + u8::from(digit != a) * digit;
                    result += place * replaced as u32;
                    remaining /= 10;

                    if remaining == 0 {
                        break result;
                    }

                    place *= 10;
                }
            }
            Self::Octal => {
                let mut remaining = state;
                let mut result = 0;
                let mut place = 1;

                while remaining >= 8 {
                    result += (remaining & 0o7) * place;
                    remaining >>= 3;
                    place *= 10;
                }

                result + remaining * place
            }
            Self::Backspace => state / 10,
        }
    }
}

#[derive(Clone)]
struct Solution {
    buttons: MicroVec<Button, 10, u8>,
}

impl Solver for Solution {
    fn new(input: &str) -> Anyhow<Self> {
        Ok(Self {
            buttons: input
                .split_ascii_whitespace()
                .filter_map(Button::parse)
                .collect(),
        })
    }

    fn part1(&mut self) -> Anyhow<impl fmt::Display> {
        let mut sum = 0;
        let mut numbers = NumberSet::EMPTY;
        let mut queue = VecDeque::from([(0, 0)]);

        while let Some((state, presses)) = queue.pop_front() {
            for button in &self.buttons {
                let next_state = button.press(state);

                if next_state != state && numbers.insert(next_state) {
                    sum += next_state;
                    let next_presses = presses + 1;

                    if next_presses < 3 {
                        queue.push_back((next_state, next_presses));
                    }
                }
            }
        }

        Ok(sum)
    }

    fn part2(&mut self) -> Anyhow<impl fmt::Display> {
        let mut sum = 0;
        let mut numbers = NumberSet::EMPTY;
        let mut queue = Vec::from([0]);

        while let Some(state) = queue.pop() {
            for button in &self.buttons {
                let next_state = button.press(state);

                if next_state != state && next_state <= MAX_VALUE && numbers.insert(next_state) {
                    sum += next_state;
                    queue.push(next_state);
                }
            }
        }

        Ok(sum)
    }
}

aoc::solution!();

#[cfg(test)]
mod test {
    use super::{Button, Solution, Solver};

    #[test]
    fn buttons() {
        let fixtures = [
            ("[9]", 9),
            ("[9] [oct]", 11),
            ("[9] [oct] [oct]", 13),
            ("[9] [oct] [bksp]", 1),
            ("[9] [/2]", 4),
            ("[9] [/2] [/2]", 2),
            ("[9] [oct] [/2]", 5),
            ("[9] [*9] [bksp]", 8),
            ("[9] [/2] [*9]", 36),
            ("[9] [*9] [/2]", 40),
            ("[9] [9] [/2]", 49),
            ("[9] [*9]", 81),
            ("[9] [*9] [1->9]", 89),
            ("[9] [9]", 99),
            ("[9] [oct] [9]", 119),
            ("[9] [*9] [oct]", 121),
            ("[9] [9] [oct]", 143),
            ("[9] [*9] [*9]", 729),
            ("[9] [*9] [9]", 819),
            ("[9] [9] [*9]", 891),
            ("[9] [9] [9]", 999),
        ];

        for (input, expected) in fixtures {
            let buttons = input.split_ascii_whitespace().filter_map(Button::parse);
            let actual = buttons.fold(0, |state, button| button.press(state));
            assert_eq!(actual, expected);
        }
    }

    const INPUT: &str = r"[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "4268");
    }

    #[test]
    fn test_part2() {
        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "35332647");
    }
}

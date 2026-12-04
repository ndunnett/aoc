const WORD: usize = u64::BITS as usize;

const DIVISORS: [u64; WORD] = {
    let mut masks = [0; WORD];
    let mut p = 1;

    while p < WORD {
        let mut distance = p;

        while distance < WORD {
            masks[distance] |= 1 << (p - 1);
            distance += p;
        }

        p += 1;
    }

    masks
};

fn matches_period(colours: &[u8], period: usize, slots: &mut Vec<u8>) -> bool {
    let repeated = period.min(colours.len() - period);
    slots.clear();
    slots.extend_from_slice(&colours[..repeated]);

    for row in colours[period..].chunks(period) {
        let mut conflict = false;

        for (slot, &colour) in slots.iter_mut().zip(row) {
            conflict |= (*slot != colour) & (*slot != b'?') & (colour != b'?');

            if *slot == b'?' {
                *slot = colour;
            }
        }

        if conflict {
            return false;
        }
    }

    true
}

#[derive(Clone)]
struct Solution {
    colours: Vec<u8>,
    ends: Vec<usize>,
}

impl Solver for Solution {
    fn new(input: &str) -> Anyhow<Self> {
        let mut colours = input.as_bytes().to_vec();
        let mut ends = Vec::new();
        let mut i = 0;

        colours.retain(|&byte| match byte {
            b'\n' => {
                ends.push(i);
                false
            }
            _ => {
                i += 1;
                true
            }
        });

        Ok(Self { colours, ends })
    }

    fn part1(&mut self) -> Anyhow<impl fmt::Display> {
        Ok(self
            .ends
            .iter()
            .fold((0, 0), |(total, start), &end| {
                let colours = &self.colours[start..end];
                let mut known = 0u64;
                let mut ruled_out = 0;

                for (i, &colour) in colours.iter().enumerate() {
                    if colour == b'?' {
                        continue;
                    }

                    let mut earlier = known;

                    while earlier != 0 {
                        let j = earlier.trailing_zeros() as usize;
                        earlier &= earlier - 1;

                        if colours[j] != colour {
                            ruled_out |= DIVISORS[i - j];
                        }
                    }

                    known |= 1 << i;
                }

                (
                    total + (ruled_out.trailing_ones() as usize + 1).min(colours.len()),
                    end,
                )
            })
            .0)
    }

    fn part2(&mut self) -> Anyhow<impl fmt::Display> {
        let len = self.colours.len();
        let mut masks = [0u64; 256];

        for (i, &colour) in self.colours[..WORD].iter().enumerate() {
            masks[colour as usize] |= 1 << i;
        }

        let wildcards = masks[b'?' as usize];

        for mask in &mut masks {
            *mask |= wildcards;
        }

        masks[b'?' as usize] = u64::MAX;
        let mut p = 1;
        let mut slots = Vec::new();

        'candidates: while p <= len - WORD {
            let mut places = u64::MAX;

            for (j, &colour) in self.colours[p..p + WORD].iter().enumerate().rev() {
                places &= masks[colour as usize];

                if places == 0 {
                    p += j + 1;
                    continue 'candidates;
                }

                places >>= 1;
            }

            if matches_period(&self.colours, p, &mut slots) {
                return Ok(p);
            }

            p += 1;
        }

        Ok((p..len)
            .find(|&p| matches_period(&self.colours, p, &mut slots))
            .unwrap_or(len))
    }
}

aoc::solution!();

#[cfg(test)]
mod test {
    use super::{Solution, Solver};

    const INPUT1: &str = r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const INPUT2: &str = r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn test_part1() {
        let mut solution = Solution::new(INPUT1).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "16");
    }

    #[test]
    fn test_part2() {
        let mut solution = Solution::new(INPUT2).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "16");
    }
}

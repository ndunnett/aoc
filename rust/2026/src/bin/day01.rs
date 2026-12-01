#[derive(Clone)]
struct Solution {
    ids: Vec<u32>,
}

impl Solver for Solution {
    fn new(input: &str) -> Anyhow<Self> {
        Ok(Self {
            ids: NumberParser::<u32>::from(input)
                .fold(FxHashMap::with_hasher(FxBuildHasher), |mut counts, id| {
                    counts
                        .entry(id)
                        .and_modify(|count| *count += 1)
                        .or_insert(1);
                    counts
                })
                .into_iter()
                .sorted_by(|(_, a), (_, b)| b.cmp(a))
                .map(|(id, _)| id)
                .collect(),
        })
    }

    fn part1(&mut self) -> Anyhow<impl fmt::Display> {
        Ok(self.ids[0] * self.ids[1] * self.ids[2])
    }

    fn part2(&mut self) -> Anyhow<impl fmt::Display> {
        let len = self.ids.len();
        Ok(self.ids[len - 1] * self.ids[len - 2] * self.ids[len - 3])
    }
}

aoc::solution!();

#[cfg(test)]
mod test {
    use super::{Solution, Solver};

    const INPUT: &str = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "186276");
    }

    #[test]
    fn test_part2() {
        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "193050");
    }
}

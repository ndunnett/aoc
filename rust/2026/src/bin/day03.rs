const GRID_SIZE: usize = 141;
const ROW_ELEMENT_SIZE: usize = usize::BITS as usize;
const ROW_ELEMENTS: usize = GRID_SIZE.div_ceil(ROW_ELEMENT_SIZE);

type Point = GenericPoint<2, usize>;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Row {
    elements: [usize; ROW_ELEMENTS],
}

impl Row {
    const EMPTY: Self = Self { elements: [0; _] };

    const fn set(&mut self, column: usize) {
        let i = column % ROW_ELEMENT_SIZE;
        self.elements[(column - i) / ROW_ELEMENT_SIZE] |= 1 << i;
    }

    const fn contains(&self, column: usize) -> bool {
        let i = column % ROW_ELEMENT_SIZE;
        column < GRID_SIZE && ((self.elements[(column - i) / ROW_ELEMENT_SIZE] >> i) & 1 > 0)
    }

    fn iter_bounded(&self, start: usize, end: usize) -> impl Iterator<Item = usize> + Clone {
        let last = end.min(GRID_SIZE - 1);
        let mut word = start / ROW_ELEMENT_SIZE;
        let last_word = last / ROW_ELEMENT_SIZE;
        let mut words = self.elements;
        words[last_word] &= usize::MAX >> (ROW_ELEMENT_SIZE - 1 - last % ROW_ELEMENT_SIZE);

        let mut bits = if start <= last {
            words[word] & (usize::MAX << (start % ROW_ELEMENT_SIZE))
        } else {
            0
        };

        std::iter::from_fn(move || {
            while bits == 0 {
                if word >= last_word {
                    return None;
                }

                word += 1;
                bits = words[word];
            }

            let column = word * ROW_ELEMENT_SIZE + bits.trailing_zeros() as usize;
            bits &= bits - 1;
            Some(column)
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Rays {
    right: u64,
    down: u64,
    diagonal: u64,
}

#[derive(Clone)]
struct Trees {
    rows: Vec<Row>,
}

impl Trees {
    fn new() -> Self {
        Self {
            rows: vec![Row::EMPTY; GRID_SIZE],
        }
    }

    fn set(&mut self, point: Point) {
        self.rows[point.y()].set(point.x())
    }

    fn contains(&self, point: Point) -> bool {
        point.y() < GRID_SIZE && self.rows[point.y()].contains(point.x())
    }

    fn rays(&self) -> Vec<[Rays; GRID_SIZE + 1]> {
        let mut rays = vec![[Rays::default(); GRID_SIZE + 1]; GRID_SIZE + 1];

        for (y, row) in self.rows.iter().enumerate().rev() {
            for x in (0..GRID_SIZE).rev() {
                let tree = u64::from(row.contains(x));

                rays[y][x] = Rays {
                    right: tree | (rays[y][x + 1].right << 1),
                    down: tree | (rays[y + 1][x].down << 1),
                    diagonal: tree | (rays[y + 1][x + 1].diagonal << 1),
                };
            }
        }

        rays
    }
}

#[derive(Clone)]
struct Solution {
    trees: Trees,
}

impl Solver for Solution {
    fn new(input: &str) -> Anyhow<Self> {
        Ok(Self {
            trees: input
                .trim_ascii()
                .bytes()
                .fold((Trees::new(), 0, 0), |(mut trees, mut x, mut y), byte| {
                    match byte {
                        b'#' => {
                            trees.set(Point::new(x, y));
                            x += 1;
                        }
                        b'.' => {
                            x += 1;
                        }
                        b'\n' => {
                            x = 0;
                            y += 1;
                        }
                        _ => unreachable!(),
                    }

                    (trees, x, y)
                })
                .0,
        })
    }

    fn part1(&mut self) -> Anyhow<impl fmt::Display> {
        let mut count = 0;

        for (y, row) in self.trees.rows.iter().enumerate() {
            let mut columns = row.iter_bounded(0, GRID_SIZE - 1);

            while let Some(a) = columns.next() {
                for b in columns.clone() {
                    count += usize::from(
                        self.trees.contains(Point::new(a, y + b - a))
                            && self.trees.contains(Point::new(b, y + b - a)),
                    );
                }
            }
        }

        Ok(count)
    }

    fn part2(&mut self) -> Anyhow<impl fmt::Display> {
        let rays = self.trees.rays();
        let last = GRID_SIZE - 1;
        let mut count = 0;

        for (ay, row) in self.trees.rows[..last].iter().enumerate() {
            for ax in row.iter_bounded(0, last - 1) {
                for dy in 0..=ax.min(last - ay - 1) {
                    let by = ay + dy;
                    let cx = ax - dy;

                    for dx in (1..=last - ax.max(by)).step_by(u64::BITS as usize) {
                        let b = rays[by][ax + dx].right;
                        let c = rays[ay + dx][cx].down;
                        let d = rays[by + dx][cx + dx].diagonal;
                        count += (b & c & d).count_ones() as usize;
                    }
                }
            }
        }

        Ok(count)
    }
}

aoc::solution!();

#[cfg(test)]
mod test {
    use super::{Solution, Solver};

    #[test]
    fn part1_1sq_1() {
        const INPUT: &str = r"#...#
.....
.....
.....
#...#
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "1");
    }

    #[test]
    fn part1_1sq_2() {
        const INPUT: &str = r".#..#
.....
.....
.#..#
.....
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "1");
    }

    #[test]
    fn part1_1sq_3() {
        const INPUT: &str = r".....
.....
.##..
.##..
.....
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "1");
    }

    #[test]
    fn part1_1sq_4() {
        const INPUT: &str = r"#.###
.##.#
##.##
.#.#.
.##.#
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "1");
    }

    #[test]
    fn part1_2sq_1() {
        const INPUT: &str = r"#..#
.##.
.##.
#..#
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "2");
    }

    #[test]
    fn part1_2sq_2() {
        const INPUT: &str = r"#...#
.....
..#.#
.....
#.#.#
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "2");
    }

    #[test]
    fn part1_2sq_3() {
        const INPUT: &str = r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "2");
    }

    #[test]
    fn part1_2sq_4() {
        const INPUT: &str = r".##..
.##.#
.....
#.##.
..##.
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "2");
    }

    #[test]
    fn part1_5sq() {
        const INPUT: &str = r"#.#.#
.....
#.#.#
.....
#.#.#
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "5");
    }

    #[test]
    fn part1_30sq() {
        const INPUT: &str = r"#####
#####
#####
#####
#####
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "30");
    }

    #[test]
    fn part2_1sq_1() {
        const INPUT: &str = r"#...#
.....
.....
.....
#...#
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "1");
    }

    #[test]
    fn part2_1sq_2() {
        const INPUT: &str = r".#...
....#
.....
#....
...#.
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "1");
    }

    #[test]
    fn part2_1sq_3() {
        const INPUT: &str = r"..#..
.....
#...#
.....
..#..
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "1");
    }

    #[test]
    fn part2_1sq_4() {
        const INPUT: &str = r"....#..
.......
#......
.......
......#
.......
..#....
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "1");
    }

    #[test]
    fn part2_6sq_1() {
        const INPUT: &str = r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "6");
    }

    #[test]
    fn part2_6sq_2() {
        const INPUT: &str = r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "6");
    }

    #[test]
    fn part2_5sq() {
        const INPUT: &str = r"#.###
.##.#
##.##
.#.#.
.##.#
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "5");
    }

    #[test]
    fn part2_196sq() {
        const INPUT: &str = r"
#######
#######
#######
#######
#######
#######
#######
";

        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "196");
    }
}

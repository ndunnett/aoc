#![feature(min_adt_const_params)]

type Id = u16;
const MAX_ID: Id = 2026;
type IdSet = BitSet<{ MAX_ID as usize }, Id>;
type Connections = MicroVec<Id, 4, u8>;
type Coord = (i32, i32);

fn read_id(bytes: &mut &[u8]) -> Id {
    let mut id = 0;
    let mut rest = &bytes[..];

    while let Some((&byte, tail)) = rest.split_first() {
        let digit = byte.wrapping_sub(b'0');

        if digit > 9 {
            break;
        }

        id = id * 10 + digit as Id;
        rest = tail;
    }

    *bytes = rest;
    id
}

fn parse_graph(input: &str) -> Vec<Connections> {
    let mut bytes = input.as_bytes();
    let mut connections = vec![Connections::new(); MAX_ID as usize + 1];

    while !bytes.is_empty() {
        let node = read_id(&mut bytes);

        match bytes {
            [b'-', rest @ ..] => bytes = rest,
            _ => unreachable!(),
        }

        loop {
            let neighbour = read_id(&mut bytes);

            for (src, dst) in [(node, neighbour), (neighbour, node)] {
                let slots = &mut connections[src as usize];

                if !slots.contains(&dst) {
                    slots.push(dst);
                }
            }

            match bytes {
                [b',', rest @ ..] => bytes = rest,
                [b'\n', rest @ ..] => {
                    bytes = rest;
                    break;
                }
                [] => break,
                _ => unreachable!(),
            }
        }
    }

    connections
}

struct Answer(Coord);

impl std::fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.0.0, self.0.1)
    }
}

#[derive(Clone)]
struct Solution {
    width: usize,
    grid: Vec<Id>,
}

impl Solution {
    #[inline(always)]
    fn locate<const TARGET: Id, const ANCHORS: [Coord; 3]>(&self) -> Anyhow<Answer> {
        const CHUNK_SIZE: usize = 32;
        let (chunks, tail) = self.grid.as_chunks::<CHUNK_SIZE>();

        let position_of = |id| -> Anyhow<Coord> {
            let (i, cells) = chunks
                .iter()
                .enumerate()
                .find(|(_, chunk)| chunk.contains(&id))
                .map_or((chunks.len(), tail), |(i, chunk)| (i, chunk.as_slice()));

            let offset = cells
                .iter()
                .position(|&cell| cell == id)
                .ok_or_else(|| anyhow!("missing light {id}"))?;

            let index = i * CHUNK_SIZE + offset;
            Ok(((index % self.width) as i32, (index / self.width) as i32))
        };

        let (p1_x, p1_y) = position_of(1)?;
        let p2 = position_of(2)?;
        let p3 = position_of(3)?;
        let pt = position_of(TARGET)?;
        let [(a1_x, a1_y), a2, a3] = ANCHORS;

        for swap in [(0, 1), (1, 0)] {
            for sx in [-1, 1] {
                for sy in [-1, 1] {
                    let transform = |(u, v)| {
                        let d = [u - p1_x, v - p1_y];
                        let (dx, dy) = (d[swap.0], d[swap.1]);
                        (a1_x + sx * dx, a1_y + sy * dy)
                    };

                    if transform(p2) == a2 && transform(p3) == a3 {
                        return Ok(Answer(transform(pt)));
                    }
                }
            }
        }

        Err(anyhow!("no grid orientation matches the anchor lights"))
    }
}

impl Solver for Solution {
    fn new(input: &str) -> Anyhow<Self> {
        let graph = parse_graph(input);
        let count = graph.iter().filter(|ns| !ns.is_empty()).count();
        let width = count.isqrt();
        let corner = graph
            .iter()
            .position(|ns| ns.len() == 2)
            .ok_or_else(|| anyhow!("no corner light"))? as Id;

        let mut grid = Vec::with_capacity(count);
        let mut seen = IdSet::new();
        seen.insert(corner);
        grid.push(corner);

        for x in 0..width - 1 {
            let next = graph[grid[x] as usize]
                .iter()
                .copied()
                .find(|&id| !seen.contains(id) && graph[id as usize].len() < 4)
                .ok_or_else(|| anyhow!("incomplete grid boundary"))?;

            seen.insert(next);
            grid.push(next);
        }

        for i in 0..count - width {
            let next = graph[grid[i] as usize]
                .iter()
                .copied()
                .find(|&id| !seen.contains(id))
                .ok_or_else(|| anyhow!("incomplete grid row"))?;

            seen.insert(next);
            grid.push(next);
        }

        Ok(Self { width, grid })
    }

    fn part1(&mut self) -> Anyhow<impl fmt::Display> {
        let mid = self.width / 2;
        Ok(self.grid[mid * self.width + mid])
    }

    fn part2(&mut self) -> Anyhow<impl fmt::Display> {
        self.locate::<2026, { [(47, 30), (29, 59), (56, 35)] }>()
    }
}

aoc::solution!();

#[cfg(test)]
mod test {
    use super::{Solution, Solver};

    const INPUT: &str = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_part1() {
        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "6");
    }

    #[test]
    fn test_part2() {
        let answer = Solution::new(INPUT)
            .unwrap()
            .locate::<7, { [(11, 20), (10, 22), (12, 20)] }>()
            .unwrap();
        assert_eq!(answer.to_string(), "12,22");
    }
}

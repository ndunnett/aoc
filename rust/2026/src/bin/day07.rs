type Point = GenericPoint<2, i32>;

#[derive(Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Id(u32);

impl Id {
    const SHOVEL: Self = Self::parse_const(&mut "SHOVEL".as_bytes()).unwrap();
    const X: Self = Self::parse_const(&mut "X".as_bytes()).unwrap();

    const fn parse_const(bytes: &mut &[u8]) -> Option<Id> {
        let mut id = 0;

        while let Some((&byte, rest)) = bytes.split_first() {
            if !byte.is_ascii_uppercase() {
                break;
            }

            id = (id << 5) | (byte - b'A' + 1) as u32;
            *bytes = rest;
        }

        if id > 0 { Some(Id(id)) } else { None }
    }

    fn parse(parser: &mut ByteParser) -> Anyhow<Id> {
        parser
            .raw(Self::parse_const)
            .ok_or_else(|| anyhow!("failed to parse ID"))
    }
}

#[derive(Clone, Copy)]
enum Constraint {
    Between(Id, Id),
    From(Point, Id),
}

#[derive(Clone, Default)]
struct Location {
    exact: Option<Point>,
    constraints: MicroVec<Constraint, 6, u8>,
}

#[derive(Default)]
struct Offsets(FxHashMap<Id, (Id, Point)>);

impl Offsets {
    fn with_capacity(capacity: usize) -> Self {
        Self(FxHashMap::with_capacity_and_hasher(capacity, FxBuildHasher))
    }

    fn root(&mut self, id: Id) -> (Id, Point) {
        let Some(&(parent, delta)) = self.0.get(&id) else {
            return (id, Point::new(0, 0));
        };

        let (root, rest) = self.root(parent);
        let result = (root, delta + rest);

        if root != parent {
            self.0.insert(id, result);
        }

        result
    }

    fn link(&mut self, id: Id, from: Id, delta: Point) -> bool {
        let (a, da) = self.root(id);
        let (b, db) = self.root(from);

        if a == b {
            false
        } else {
            self.0.insert(a, (b, db + delta - da));
            true
        }
    }
}

#[derive(Clone)]
struct Solution {
    locations: FxHashMap<Id, Location>,
}

impl Solution {
    fn resolve_location(&self, id: Id, visiting: &mut FxHashSet<Id>) -> Anyhow<Point> {
        let location = self.locations.get(&id);

        if let Some(point) = location.and_then(|loc| loc.exact) {
            return Ok(point);
        }

        let evaluate = |constraint, visiting: &mut FxHashSet<Id>| -> Anyhow<Point> {
            match constraint {
                Constraint::Between(a, b) => Ok((self.resolve_location(a, visiting)?
                    + self.resolve_location(b, visiting)?)
                .scalar_div(2)),
                Constraint::From(delta, from) => Ok(self.resolve_location(from, visiting)? + delta),
            }
        };

        if let Some(location) = location
            && visiting.insert(id)
        {
            let point = location
                .constraints
                .iter()
                .find_map(|&c| evaluate(c, visiting).ok());

            visiting.remove(&id);

            if let Some(point) = point {
                return Ok(point);
            }
        }

        evaluate(self.infer_constraint(id)?, visiting)
    }

    fn infer_constraint(&self, id: Id) -> Anyhow<Constraint> {
        let (&anchor, at) = self
            .locations
            .iter()
            .find_map(|(id, loc)| Some((id, loc.exact?)))
            .ok_or_else(|| anyhow!("no exact location to anchor {}", id.0))?;

        let capacity = self.locations.len();
        let mut offsets = Offsets::with_capacity(capacity);
        let mut midpoints = Vec::with_capacity(capacity);

        for (&name, location) in &self.locations {
            if let Some(point) = location.exact {
                offsets.link(name, anchor, point - at);
            }

            for &constraint in &location.constraints {
                match constraint {
                    Constraint::From(delta, from) => {
                        offsets.link(name, from, delta);
                    }
                    Constraint::Between(a, b) => midpoints.push((name, a, b)),
                }
            }
        }

        let mut seen = FxHashMap::with_capacity_and_hasher(3 * midpoints.len(), FxBuildHasher);

        loop {
            let (root, delta) = offsets.root(id);
            let (origin, base) = offsets.root(anchor);

            if root == origin {
                return Ok(Constraint::From(delta - base, anchor));
            }

            seen.clear();
            let mut changed = false;

            midpoints.retain(|&(m, a, b)| {
                let (rm, dm) = offsets.root(m);
                let (ra, da) = offsets.root(a);
                let (rb, db) = offsets.root(b);

                if ra == rb {
                    if rm != ra {
                        changed |= offsets.link(m, ra, (da + db).scalar_div(2));
                    }
                    return false;
                }

                if rm == rb {
                    changed |= offsets.link(a, rm, dm.scalar(2) - db);
                    return false;
                }

                if rm == ra {
                    changed |= offsets.link(b, rm, dm.scalar(2) - da);
                    return false;
                }

                for (name, scale, left, right, delta) in [
                    (m, 2, ra.min(rb), ra.max(rb), da + db),
                    (a, 1, rm, rb, dm.scalar(2) - db),
                    (b, 1, rm, ra, dm.scalar(2) - da),
                ] {
                    if let Some((other, previous)) =
                        seen.insert((scale, left, right), (name, delta))
                    {
                        changed |= offsets.link(name, other, (delta - previous).scalar_div(scale));
                    }
                }

                true
            });

            if !changed {
                return Err(anyhow!("no constraint fixes the coordinates of {}", id.0));
            }
        }
    }
}

fn parse_point(parser: &mut ByteParser) -> Anyhow<Point> {
    if let (Some(x), true, Some(y)) = parser.apply3(
        ByteParser::number_signed,
        |p| p.consume(b","),
        ByteParser::number_signed,
    ) {
        Ok(Point::new(x, y))
    } else {
        Err(anyhow!("failed to parse point"))
    }
}

impl Solver for Solution {
    fn new(input: &str) -> Anyhow<Self> {
        let count = input.lines().count();
        let mut locations = FxHashMap::with_capacity_and_hasher(count, FxBuildHasher);
        let mut parser = ByteParser::from(input);

        while !parser.is_empty() && !(parser.consume(b"\n") && parser.is_empty()) {
            let id = parser.apply(Id::parse)?;
            let location: &mut Location = locations.entry(id).or_default();

            if parser.consume(b" is at ") {
                location.exact = Some(parser.apply(parse_point)?);
                continue;
            }

            let constraint = if parser.consume(b" is between ") {
                let (Ok(a), true, Ok(b)) =
                    parser.apply3(Id::parse, |p| p.consume(b" and "), Id::parse)
                else {
                    return Err(anyhow!("failed to parse 'between' constraint"));
                };

                Constraint::Between(a, b)
            } else if parser.consume(b" is ") {
                let (Ok(point), true, Ok(from)) =
                    parser.apply3(parse_point, |p| p.consume(b" from "), Id::parse)
                else {
                    return Err(anyhow!("failed to parse 'from' constraint"));
                };

                Constraint::From(point, from)
            } else {
                return Err(anyhow!("invalid line"));
            };

            location.constraints.push(constraint);
        }

        Ok(Self { locations })
    }

    fn part1(&mut self) -> Anyhow<impl fmt::Display> {
        self.resolve_location(Id::SHOVEL, &mut FxHashSet::default())
    }

    fn part2(&mut self) -> Anyhow<impl fmt::Display> {
        self.resolve_location(Id::X, &mut FxHashSet::default())
    }
}

aoc::solution!();

#[cfg(test)]
mod test {
    use super::{Solution, Solver};

    const INPUT: &str = r"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
D is between J and X
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
F is +10,-20 from J
";

    #[test]
    fn test_part1() {
        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part1().unwrap().to_string();
        assert_eq!(answer, "[10185, 13797]");
    }

    #[test]
    fn test_part2() {
        let mut solution = Solution::new(INPUT).unwrap();
        let answer = solution.part2().unwrap().to_string();
        assert_eq!(answer, "[11052, 13597]");
    }
}

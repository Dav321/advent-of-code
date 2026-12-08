use crate::day::Day;
use std::collections::HashMap;

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
enum Coord {
    Abs(i32, i32),
    Rel(&'static str, i32, i32),
    Bet(&'static str, &'static str),
}

pub struct Day7 {
    coords: HashMap<&'static str, Coord>,
}

impl Day7 {
    fn solve_rec(&self, id: &'static str) -> (i32, i32) {
        match self.coords[id] {
            Coord::Abs(x, y) => (x, y),
            Coord::Rel(id1, dx, dy) => {
                let (x, y) = self.solve_rec(id1);
                (x + dx, y + dy)
            }
            Coord::Bet(id1, id2) => {
                let (x1, y1) = self.solve_rec(id1);
                let (x2, y2) = self.solve_rec(id2);
                ((x1 + x2) / 2, (y1 + y2) / 2)
            }
        }
    }
}

impl Day for Day7 {
    fn new(input: &'static str) -> Day7 {
        let parse_coords = |s: &str| {
            let (x, y) = s.split_once(",").unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        };
        let coords = input
            .lines()
            .map(|line| {
                let mut split = line.split_whitespace().collect::<Vec<_>>();
                match split.as_slice() {
                    [id, "is", "at", coords] => {
                        let coords = parse_coords(coords);
                        (*id, Coord::Abs(coords.0, coords.1))
                    }
                    [id, "is", coords, "from", id1] => {
                        let coords = parse_coords(coords);
                        (*id, Coord::Rel(id1, coords.0, coords.1))
                    }
                    [id, "is", "between", id1, "and", id2] => (*id, Coord::Bet(id1, id2)),
                    _ => panic!("Invalid coord {split:?}"),
                }
            })
            .collect();

        Self { coords }
    }

    fn solve0(&self) -> i64 {
        let (x, y) = self.solve_rec("SHOVEL");
        println!("{},{}", x, y);
        -1
    }

    fn solve1(&self) -> i64 {
        0
    }
}

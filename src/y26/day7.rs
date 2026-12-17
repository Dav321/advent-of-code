use crate::day::{Day, Solution};
use std::collections::HashMap;
use z3::Solver;
use z3::ast::{Complex, Int, Real};

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
enum Coord {
    Abs(i32, i32),
    Rel(&'static str, i32, i32),
    Bet(&'static str, &'static str),
}

pub struct Day7 {
    coords: Vec<(&'static str, Coord)>,
}

impl Day7 {
    fn solve_rec(map: &HashMap<&str, Coord>, id: &'static str) -> (i32, i32) {
        match map[id] {
            Coord::Abs(x, y) => (x, y),
            Coord::Rel(id1, dx, dy) => {
                let (x, y) = Self::solve_rec(map, id1);
                (x + dx, y + dy)
            }
            Coord::Bet(id1, id2) => {
                let (x1, y1) = Self::solve_rec(map, id1);
                let (x2, y2) = Self::solve_rec(map, id2);
                ((x1 + x2) / 2, (y1 + y2) / 2)
            }
        }
    }

    fn new_complex(x: i32, y: i32) -> Complex {
        Complex::new(
            &Real::from_int(&Int::from_i64(x as i64)),
            &Real::from_int(&Int::from_i64(y as i64)),
        )
    }
}

impl Day for Day7 {
    fn new(input: &'static str) -> Day7 {
        let parse_coords = |s: &str| {
            let (x, y) = s.split_once(",").unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        };

        let coords: Vec<(&str, Coord)> = input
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

    fn solve0(&self) -> impl Solution {
        let map = self.coords.iter().copied().collect();
        let (x, y) = Self::solve_rec(&map, "SHOVEL");
        format!("{},{}", x, y)
    }

    fn solve1(&self) -> impl Solution {
        let solver = Solver::new();
        let mut vars = HashMap::new();
        for (id, coord) in &self.coords {
            vars.entry(*id).or_insert(Complex::new_const(*id));
            match coord {
                Coord::Abs(x, y) => {
                    solver.assert(Complex::eq(&vars[id], Self::new_complex(*x, *y)));
                }
                Coord::Rel(id1, dx, dy) => {
                    vars.entry(*id1).or_insert(Complex::new_const(*id1));
                    solver.assert(Complex::eq(
                        &vars[id],
                        &vars[id1] + Self::new_complex(*dx, *dy),
                    ))
                }
                Coord::Bet(id1, id2) => {
                    vars.entry(*id1).or_insert(Complex::new_const(*id1));
                    vars.entry(*id2).or_insert(Complex::new_const(*id2));
                    solver.assert(Complex::eq(
                        &vars[id],
                        (&vars[id1] + &vars[id2]) / Self::new_complex(2, 0),
                    ));
                }
            }
        }
        let (names, values): (Vec<&str>, Vec<&Complex>) = vars.iter().unzip();
        for solution in solver.solutions(values, true) {
            let vars = names
                .iter()
                .copied()
                .zip(solution.iter())
                .collect::<HashMap<_, _>>();
            if let Some(((x, 1), (y, 1))) = vars["X"].as_rationals() {
                return format!("{},{}", x, y);
            }
        }
        panic!("No solution found");
    }
}

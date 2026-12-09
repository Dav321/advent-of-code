use crate::day::Day;
use crate::utils::utils_2d::{Map2d, Point2d};
use crate::y26::day9::Tile::*;
use std::fmt::{Display, Write};

pub struct Day9 {
    map: Map2d<Tile>,
}

impl Day for Day9 {
    fn new(input: &str) -> Self {
        let map = input
            .lines()
            .map(|line| line.chars().map(Tile::from).collect())
            .collect();
        let map = Map2d::new(map).rotate();
        Self { map }
    }

    fn solve0(&self) -> i64 {
        let mut map = self.map.clone();
        map = Self::solve_map(map);

        let mut res = 0;
        let (x_m, y_m) = map.size();
        for x in 0..x_m {
            for y in 0..y_m {
                let t = map.get(Point2d::new(x, y));
                let base = match t {
                    Obstruction | Damaged => continue,
                    UpDown => 2,
                    LeftRight => 3,
                    DownRight => 5,
                    DownLeft => 7,
                    UpRight => 11,
                    UpLeft => 13,
                };
                let pos = 1 + x * 1000 + y;
                res += base * pos;
            }
        }
        res as i64
    }

    fn solve1(&self) -> i64 {
        0
    }
}

impl Day9 {
    fn solve_map(mut map: Map2d<Tile>) -> Map2d<Tile> {
        let mut changed = true;
        while changed {
            changed = false;
            map = map.map(|&tile, pos| {
                let new = Self::recompute_tile(tile, pos, &map);
                if new != tile {
                    changed = true;
                }
                new
            });
        }
        map
    }

    fn recompute_tile(tile: Tile, pos: Point2d, map: &Map2d<Tile>) -> Tile {
        if tile != Damaged {
            return tile;
        }
        let bounds = map.bounds();
        let u: u8 = pos
            .up()
            .and_then(|p| p.inside(bounds))
            .map(|p| map.get(p))
            .map(|&t| match t {
                Damaged => 1,
                UpDown | DownRight | DownLeft => 2,
                _ => 0,
            })
            .unwrap_or(0);
        let d: u8 = pos
            .down()
            .and_then(|p| p.inside(bounds))
            .map(|p| map.get(p))
            .map(|&t| match t {
                Damaged => 1,
                UpLeft | UpDown | UpRight => 2,
                _ => 0,
            })
            .unwrap_or(0);
        let l: u8 = pos
            .left()
            .and_then(|p| p.inside(bounds))
            .map(|p| map.get(p))
            .map(|&t| match t {
                Damaged => 1,
                UpRight | LeftRight | DownRight => 2,
                _ => 0,
            })
            .unwrap_or(0);
        let r: u8 = pos
            .right()
            .and_then(|p| p.inside(bounds))
            .map(|p| map.get(p))
            .map(|&t| match t {
                Damaged => 1,
                UpLeft | LeftRight | DownLeft => 2,
                _ => 0,
            })
            .unwrap_or(0);

        match [u, d, l, r] {
            [2, 2, a, b] if a != 2 && b != 2 => UpDown,
            [a, b, 0, 0] if a != 0 && b != 0 => UpDown,
            [a, b, 2, 2] if a != 2 && b != 2 => LeftRight,
            [0, 0, a, b] if a != 0 && b != 0 => LeftRight,
            [a, 2, 2, b] if a != 2 && b != 2 => DownLeft,
            [0, a, b, 0] if a != 0 && b != 0 => DownLeft,
            [a, 2, b, 2] if a != 2 && b != 2 => DownRight,
            [0, a, 0, b] if a != 0 && b != 0 => DownRight,
            [2, a, 2, b] if a != 2 && b != 2 => UpLeft,
            [a, 0, b, 0] if a != 0 && b != 0 => UpLeft,
            [2, a, b, 2] if a != 2 && b != 2 => UpRight,
            [a, 0, 0, b] if a != 0 && b != 0 => UpRight,
            _ => Damaged,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
enum Tile {
    Obstruction,
    #[default]
    Damaged,
    UpDown,
    LeftRight,
    DownRight,
    DownLeft,
    UpLeft,
    UpRight,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(match self {
            Obstruction => '#',
            Damaged => '.',
            UpDown => '|',
            LeftRight => '-',
            DownRight => 'F',
            DownLeft => '7',
            UpLeft => 'J',
            UpRight => 'L',
        })
    }
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Obstruction,
            '.' => Damaged,
            '|' => UpDown,
            '-' => LeftRight,
            'F' => DownRight,
            '7' => DownLeft,
            'L' => UpRight,
            'J' => UpLeft,
            _ => panic!("invalid tile {value}"),
        }
    }
}

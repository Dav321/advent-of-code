use crate::day::{Day, Solution};
use crate::utils::utils_2d::Direction::*;
use crate::utils::utils_2d::{DIRS, Direction, Map2d, Point2d};
use crate::y26::day9::Tile::*;
use rayon::iter::ParallelIterator;
use rayon::prelude::IntoParallelRefIterator;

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

    fn solve0(&self) -> impl Solution {
        let mut map = self.map.clone();
        map = Self::solve_map(map);
        Self::cost(&map)
    }

    fn solve1(&self) -> impl Solution {
        let map = self.map.clone();
        let map = Self::solve_map(map);
        let map = Self::solve_rec(map).unwrap();
        Self::cost(&map)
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

    fn solve_rec(map: Map2d<Tile>) -> Option<Map2d<Tile>> {
        let Some(pos) = map.find_one(Damaged) else {
            let not_obstructed = map.iter().filter(|&&t| t != Obstruction).count();
            return (Self::bfs(&map) == not_obstructed).then_some(map);
        };
        Self::recompute_tile_options(pos, &map)
            .par_iter()
            .find_map_any(|tile| {
                let mut map = map.clone();
                map.set(pos, *tile);
                map = Self::solve_map(map);
                let not_obstructed = map.iter().filter(|&&t| t != Obstruction).count();
                if Self::bfs(&map) < not_obstructed {
                    return None;
                }
                Self::solve_rec(map)
            })
    }

    fn cost(map: &Map2d<Tile>) -> usize {
        let mut cost = 0;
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
                cost += base * pos;
            }
        }
        cost
    }

    fn recompute_tile(tile: Tile, pos: Point2d, map: &Map2d<Tile>) -> Tile {
        if tile != Damaged {
            return tile;
        }
        let options = Self::recompute_tile_options(pos, map);
        if options.len() == 1 {
            options[0]
        } else {
            Damaged
        }
    }

    fn recompute_tile_options(pos: Point2d, map: &Map2d<Tile>) -> Vec<Tile> {
        let dirs = [Up, Down, Left, Right];
        let conn = Self::connections(pos, map);
        let two: Vec<_> = conn
            .iter()
            .enumerate()
            .filter(|&(_, &c)| c == 2)
            .map(|(i, _)| i)
            .collect();

        match two.len() {
            2 => vec![Tile::from((dirs[two[0]], dirs[two[1]]))],
            1 => dirs
                .iter()
                .zip(conn)
                .filter(|&(_, c)| c == 1)
                .map(|(&dir, _)| dir)
                .map(|dir| Tile::from((dirs[two[0]], dir)))
                .collect(),
            0 => {
                let dirs = conn
                    .iter()
                    .zip(dirs.iter())
                    .filter(|&(c, _)| *c == 1)
                    .map(|(_, &dir)| dir)
                    .collect::<Vec<_>>();
                let mut res = Vec::new();
                for i in 0..dirs.len() {
                    for j in i + 1..dirs.len() {
                        res.push(Tile::from((dirs[i], dirs[j])));
                    }
                }
                res
            }
            _ => Vec::new(),
        }
    }

    fn bfs(map: &Map2d<Tile>) -> usize {
        let bounds = map.bounds();
        let mut seen = map.clone();
        let start = map.find_one(DownRight).unwrap();
        seen.set(start, Obstruction);

        let mut stack = vec![start];
        let mut counter = 1;
        while let Some(current) = stack.pop() {
            let tile = *map.get(current);
            for dir in DIRS {
                if !(tile.dir(dir) || tile == Damaged) {
                    continue;
                }
                let Some(next) = current.go(dir).and_then(|p| p.inside(bounds)) else {
                    continue;
                };
                let next_tile = *seen.get(next);
                if !(next_tile == Damaged || next_tile.dir(-dir)) {
                    continue;
                }
                seen.set(next, Obstruction);
                counter += 1;
                stack.push(next);
            }
        }

        counter
    }

    fn connections(pos: Point2d, map: &Map2d<Tile>) -> [u8; 4] {
        let bounds = map.bounds();
        [Up, Down, Left, Right].map(|d| {
            pos.go(d)
                .and_then(|p| p.inside(bounds))
                .map(|p| *map.get(p))
                .map(|t| match t {
                    Damaged => 1,
                    t if t.dir(-d) => 2,
                    _ => 0,
                })
                .unwrap_or(0)
        })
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

impl Tile {
    fn dir(&self, dir: Direction) -> bool {
        match dir {
            Up => *self == UpDown || *self == UpLeft || *self == UpRight,
            Down => *self == DownRight || *self == DownLeft || *self == UpDown,
            Left => *self == LeftRight || *self == DownLeft || *self == UpLeft,
            Right => *self == LeftRight || *self == UpRight || *self == DownRight,
        }
    }
}

impl From<(Direction, Direction)> for Tile {
    fn from(value: (Direction, Direction)) -> Self {
        match value {
            (Up, Down) | (Down, Up) => UpDown,
            (Left, Right) | (Right, Left) => LeftRight,
            (Down, Right) | (Right, Down) => DownRight,
            (Down, Left) | (Left, Down) => DownLeft,
            (Up, Left) | (Left, Up) => UpLeft,
            (Up, Right) | (Right, Up) => UpRight,
            (Up, Up) | (Down, Down) | (Left, Left) | (Right, Right) => panic!("invalid state"),
        }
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

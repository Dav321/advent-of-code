use crate::day::{Day, Solution};
use crate::utils::utils_2d::Direction::{Down, Left, Right, Up};
use crate::utils::utils_2d::{DIRS, Direction, Map2d, Point2d};
use std::collections::HashMap;

pub struct Day12 {
    recursive: HashMap<char, Map2d<char>>,
    mundane: HashMap<char, Map2d<bool>>,
}

impl Day for Day12 {
    fn new(input: &str) -> Self {
        let mut recursive = HashMap::new();
        let mut mundane = HashMap::new();
        for room in input.split("Room ").skip(1) {
            let (declaration, rem) = room.split_once("\n\n").unwrap();
            let (rec, mun) = rem.split_once("\n\n").unwrap();
            let name = declaration.chars().nth(1).unwrap();
            let rec = rec
                .lines()
                .map(|l| l.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();
            recursive.insert(name, Map2d::new(rec).rotate());
            let mun = mun
                .trim()
                .lines()
                .map(|l| l.chars().map(|c| c == '#').collect::<Vec<_>>())
                .collect::<Vec<_>>();
            mundane.insert(name, Map2d::new(mun).rotate());
        }
        Self { recursive, mundane }
    }

    fn solve0(&self) -> impl Solution {
        let mut prev: HashMap<char, Room> = self
            .mundane
            .iter()
            .map(|(k, map)| (*k, Self::mundane(map)))
            .collect();
        for _ in 0..8 {
            prev = self
                .recursive
                .iter()
                .map(|(k, map)| (*k, Self::recursive(map, &prev)))
                .collect();
        }
        let room = Self::recursive(&self.recursive[&'T'], &prev);
        // -1 because we start inside the map
        room.left_right.unwrap() - 1
    }

    fn solve1(&self) -> impl Solution {
        0
    }
}

impl Day12 {
    fn mundane(map: &Map2d<bool>) -> Room {
        let (x, y) = map.size();
        let (x, y) = (x - 1, y - 1);
        // up, down, left, right
        let points = [
            Point2d::new(x / 2, 0),
            Point2d::new(x / 2, y),
            Point2d::new(0, y / 2),
            Point2d::new(x, y / 2),
        ];
        let distance = [
            Self::distance_mundane(map, points[Up as usize]),
            Self::distance_mundane(map, points[Down as usize]),
            Self::distance_mundane(map, points[Left as usize]),
        ];
        Room {
            up_down: distance[Up as usize][points[Down as usize]],
            left_right: distance[Left as usize][points[Right as usize]],
            down_right: distance[Down as usize][points[Right as usize]],
            down_left: distance[Down as usize][points[Left as usize]],
            up_right: distance[Up as usize][points[Right as usize]],
            up_left: distance[Up as usize][points[Left as usize]],
        }
    }

    fn distance_mundane(map: &Map2d<bool>, start: Point2d) -> Map2d<Option<i64>> {
        let bounds = map.bounds();
        let mut distance = Map2d::new(vec![vec![None; bounds[3]]; bounds[2]]);
        distance[start] = Some(1);
        let mut stack = vec![(start, 1)];

        while let Some((p, d)) = stack.pop() {
            for dir in DIRS {
                let Some(next) = p.go(dir).and_then(|n| n.inside(bounds)) else {
                    continue;
                };
                let next_t = map[next];
                if next_t {
                    // Wall
                    continue;
                }
                if let Some(next_d) = distance[next]
                    && next_d < d + 1
                {
                    continue;
                }
                distance[next] = Some(d + 1);
                stack.push((next, d + 1));
            }
        }

        distance
    }

    fn recursive(map: &Map2d<char>, prev: &HashMap<char, Room>) -> Room {
        let (x, y) = map.size();
        let (x, y) = (x - 1, y - 1);
        let points = [
            (Point2d::new(x / 2, 0), Up),
            (Point2d::new(x / 2, y), Down),
            (Point2d::new(0, y / 2), Left),
            (Point2d::new(x, y / 2), Right),
        ];
        let distance = [
            Self::distance_recursive(map, prev, points[Up as usize]),
            Self::distance_recursive(map, prev, points[Down as usize]),
            Self::distance_recursive(map, prev, points[Left as usize]),
        ];

        Room {
            up_down: distance[Up as usize][Down as usize],
            left_right: distance[Left as usize][Right as usize],
            down_right: distance[Down as usize][Right as usize],
            down_left: distance[Down as usize][Left as usize],
            up_right: distance[Up as usize][Right as usize],
            up_left: distance[Up as usize][Left as usize],
        }
    }

    fn distance_recursive(
        map: &Map2d<char>,
        prev: &HashMap<char, Room>,
        start: (Point2d, Direction),
    ) -> [Option<i64>; 4] {
        let bounds = map.bounds();
        let mut distance = HashMap::new();
        distance.insert(start, 0);
        let mut stack = vec![(start.0, start.1, 0)];
        let mut res = [None; 4];

        while let Some((point, from, dist)) = stack.pop() {
            let curr_t = prev[&map[point]];
            for (to, cost) in curr_t.directions(from) {
                let dist = dist + cost;
                let Some(next) = point.go(to).and_then(|n| n.inside(bounds)) else {
                    // Out of bounds -> exit
                    let i = to as usize;
                    if let Some(res_d) = res[i]
                        && res_d < dist
                    {
                        continue;
                    }
                    res[i] = Some(dist);
                    continue;
                };
                let next_t = prev[&map[next]];
                if !next_t.dir(-to) {
                    // Wall
                    continue;
                }
                let key = (next, -to);
                if let Some(&next_d) = distance.get(&key)
                    && next_d < dist
                {
                    continue;
                }
                distance.insert(key, dist);
                stack.push((key.0, key.1, dist));
            }
        }

        res
    }
}

#[derive(Copy, Clone)]
struct Room {
    up_down: Option<i64>,
    left_right: Option<i64>,
    down_right: Option<i64>,
    down_left: Option<i64>,
    up_right: Option<i64>,
    up_left: Option<i64>,
}

impl Room {
    fn cost(&self, from: Direction, to: Direction) -> Option<i64> {
        match (from, to) {
            (Up, Down) | (Down, Up) => self.up_down,
            (Left, Right) | (Right, Left) => self.left_right,
            (Down, Right) | (Right, Down) => self.down_right,
            (Down, Left) | (Left, Down) => self.down_left,
            (Up, Left) | (Left, Up) => self.up_left,
            (Up, Right) | (Right, Up) => self.up_right,
            (Up, Up) | (Down, Down) | (Left, Left) | (Right, Right) => panic!(":("),
        }
    }

    fn dir(&self, from: Direction) -> bool {
        match from {
            Up => self.up_down.is_some() || self.up_right.is_some() || self.up_left.is_some(),
            Down => self.up_down.is_some() || self.down_right.is_some() || self.down_left.is_some(),
            Left => self.left_right.is_some() || self.down_left.is_some() || self.up_left.is_some(),
            Right => {
                self.left_right.is_some() || self.down_right.is_some() || self.up_right.is_some()
            }
        }
    }

    fn directions(&self, from: Direction) -> Vec<(Direction, i64)> {
        DIRS.iter()
            .filter(|&&d| d != from)
            .filter_map(|&d| self.cost(from, d).map(|c| (d, c)))
            .collect::<Vec<_>>()
    }
}

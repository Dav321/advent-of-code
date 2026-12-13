use crate::day::Day;
use crate::utils::utils_2d::{DIRS, Map2d};
use crate::y26::day10::Tile::*;

pub struct Day10 {
    maps: Vec<Map2d<Tile>>,
}

impl Day for Day10 {
    fn new(input: &str) -> Self {
        let mut maps = Vec::new();
        for map in input.split("\n\n") {
            let parsed: Vec<Vec<Tile>> = map
                .lines()
                .map(|line| line.chars().map(Tile::from).collect())
                .collect();
            maps.push(Map2d::new(parsed).rotate());
        }

        Self { maps }
    }

    fn solve0(&self) -> i64 {
        let mut res = 1;
        for map in &self.maps {
            res *= Self::shelter_distance(map);
        }
        res
    }

    fn solve1(&self) -> i64 {
        0
    }
}

impl Day10 {
    fn shelter_distance(map: &Map2d<Tile>) -> i64 {
        let bounds = map.bounds();
        let mut distance = Map2d::new(vec![vec![u16::MAX; bounds[3]]; bounds[2]]);
        let mut stack = map
            .enumerate()
            .filter(|(_, t)| **t == Robot)
            .map(|(p, _)| (p, 0))
            .collect::<Vec<_>>();

        while let Some((p, d)) = stack.pop() {
            for dir in DIRS {
                let Some(next) = p.go(dir).and_then(|n| n.inside(bounds)) else {
                    continue;
                };
                let next_t = map[next];
                if next_t == Wall {
                    continue;
                }
                if distance[next] < d + 1 {
                    continue;
                }
                distance.set(next, d + 1);
                stack.push((next, d + 1));
            }
        }

        map.enumerate()
            .filter(|(_, t)| **t == Shelter)
            .map(|(p, _)| distance[p] as i64)
            .sum()
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Default)]
enum Tile {
    #[default]
    Empty,
    Wall,
    Robot,
    Shelter,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Empty,
            '#' => Wall,
            '@' => Robot,
            'S' => Shelter,
            _ => panic!("invalid tile {c}"),
        }
    }
}

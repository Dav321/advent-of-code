use crate::day::{Day, Solution};
use crate::utils::utils_2d::{DIRS, Direction, Map2d, Point2d};
use crate::y26::day10::Tile::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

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

    fn solve0(&self) -> impl Solution {
        let mut res = 1;
        for map in &self.maps {
            let distance = Self::distance_map(map);
            let sum: i64 = map
                .find_all(Robot)
                .iter()
                .map(|&p| distance[p] as i64)
                .sum();
            res *= sum;
        }
        res
    }

    fn solve1(&self) -> impl Solution {
        let mut res = 1;
        for map in &self.maps {
            res *= Self::broadcast(map);
        }
        res
    }
}

impl Day10 {
    fn distance_map(map: &Map2d<Tile>) -> Map2d<u16> {
        let bounds = map.bounds();
        let mut distance = Map2d::new(vec![vec![u16::MAX; bounds[3]]; bounds[2]]);
        let mut stack = map
            .find_all(Shelter)
            .iter()
            .map(|&p| (p, 0))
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

        distance
    }

    fn broadcast(map: &Map2d<Tile>) -> u16 {
        let bounds = map.bounds();
        let distance = Self::distance_map(map);
        let heuristic = |p: &Vec<Point2d>| p.iter().map(|&p| distance[p]).max().unwrap();
        let mov = |p: Point2d, dir: Direction| {
            p.go(dir)
                .and_then(|next| next.inside(bounds))
                .and_then(|next| (map[next] != Wall).then_some(next))
                .unwrap_or(p)
        };
        let moves = |p: &Vec<Point2d>| {
            DIRS.iter()
                .map(|&dir| p.iter().map(|&pos| mov(pos, dir)).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        };

        let robots = map.find_all(Robot);
        let mut best = HashMap::from([(robots.clone(), 0u16)]);
        let mut heap = BinaryHeap::from([Reverse((heuristic(&robots), robots))]);
        while let Some(Reverse((_, positions))) = heap.pop() {
            let d = best[&positions];
            if positions.iter().all(|&p| map[p] == Shelter) {
                return d;
            }
            let d = d + 1;
            for mov in moves(&positions) {
                if d < best.get(&mov).copied().unwrap_or(u16::MAX) {
                    best.insert(mov.clone(), d);
                    heap.push(Reverse((d + heuristic(&mov), mov)));
                }
            }
        }
        unreachable!()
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

use crate::day::Day;
use std::collections::{HashMap, VecDeque};
use std::str::FromStr;

pub struct Day6 {
    map: Vec<Vec<u16>>,
}

impl Day for Day6 {
    fn new(input: &str) -> Self {
        let mut connections: HashMap<u16, Vec<u16>> = HashMap::new();
        for line in input.lines() {
            let (node, rem) = line.split_once("-").unwrap();
            let node = u16::from_str(node).unwrap();
            let mut connected: Vec<u16> =
                rem.split(',').map(|c| u16::from_str(c).unwrap()).collect();
            for c in &connected {
                connections
                    .entry(*c)
                    .and_modify(|vec| vec.push(node))
                    .or_insert(vec![node]);
            }
            connections
                .entry(node)
                .and_modify(|vec| vec.append(&mut connected))
                .or_insert(connected);
        }

        //find a corner
        let corner = connections.iter().find(|(k, v)| v.len() == 2).unwrap().0;

        // walk edge
        let mut edge: VecDeque<u16> = VecDeque::new();
        edge.push_back(*corner);
        let mut corner2 = None;
        while corner2.is_none() {
            let last = edge.back().unwrap();
            let next = connections[last]
                .iter()
                .filter(|c| !edge.contains(*c))
                .find(|i| connections[*i].len() < 4)
                .unwrap();
            if connections[next].len() == 2 {
                corner2 = Some(*next);
            }
            edge.push_back(*next);
        }
        let edge = Vec::from(edge);
        println!("{:?}", edge);

        //build map
        let size = edge.len();
        let mut map = vec![Vec::from(edge)];
        for y in 1..size {
            map.push(Vec::new());
            for x in 0..size {
                let top = map[y - 1][x];
                let this = *connections[&top]
                    .iter()
                    .filter(|n| {
                        !(map[y - 1].contains(n)
                            || map
                                .get(y.saturating_sub(2))
                                .unwrap_or(&Vec::new())
                                .contains(n))
                    })
                    .next()
                    .unwrap();
                map[y].push(this);
            }
        }

        Self { map }
    }

    fn solve0(&self) -> i64 {
        let size = self.map.len();
        self.map[size / 2][size / 2] as i64
    }

    fn solve1(&self) -> i64 {
        0
    }
}

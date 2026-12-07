use crate::day::Day;
use crate::utils::utils_2d::{Map2d, Point2d};
use std::collections::{HashMap, VecDeque};
use std::iter::Map;
use std::str::FromStr;

pub struct Day6 {
    map: Map2d<u16>,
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

        let map = Map2d::new(map);
        Self { map }
    }

    fn solve0(&self) -> i64 {
        let size = self.map.inner().len();
        *self.map.get(Point2d::new(size / 2, size / 2)) as i64
    }

    fn solve1(&self) -> i64 {
        let nodes = [1, 2, 3];
        let coords: [(i8, i8); 3] = [(47, 30), (29, 59), (56, 35)];
        let actual: Vec<(i8, i8)> = [
            self.map.find_one(nodes[0]).unwrap(),
            self.map.find_one(nodes[1]).unwrap(),
            self.map.find_one(nodes[2]).unwrap(),
        ]
        .iter()
        .map(|p| (p.x as i8, p.y as i8))
        .collect();
        let transforms: [[i8; 4]; 8] = [
            [1, 0, 0, 1],
            [0, -1, 1, 0],
            [-1, 0, 0, -1],
            [0, 1, -1, 0],
            [-1, 0, 0, 1],
            [1, 0, 0, -1],
            [0, 1, 1, 0],
            [0, -1, -1, 0],
        ];
        let prod = |(x, y): (i8, i8), m: [i8; 4]| (x * m[0] + y * m[1], x * m[2] + y * m[3]);

        let point = self.map.find_one(2026).unwrap();
        let point = (point.x as i8, point.y as i8);
        let new = transforms
            .iter()
            .find_map(|m| {
                let r = prod(actual[0], *m);
                let t = (coords[0].0 - r.0, coords[0].1 - r.1);
                let add = |p: (i8, i8)| (prod(p, *m).0 + t.0, prod(p, *m).1 + t.1);
                actual
                    .iter()
                    .zip(&coords)
                    .all(|(act, cds)| add(*act) == *cds)
                    .then(|| add(point))
            })
            .unwrap();

        println!("{},{}", new.0, new.1);
        -1
    }
}

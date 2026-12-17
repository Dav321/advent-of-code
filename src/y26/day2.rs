use crate::day::{Day, Solution};
use std::ops::{Add, Sub};

#[derive(Debug, Copy, Clone)]
struct Waypoint(i8);

impl Waypoint {
    fn new(c: char) -> Self {
        match c {
            'r' => Waypoint(0),
            'o' => Waypoint(1),
            'y' => Waypoint(2),
            'g' => Waypoint(3),
            'b' => Waypoint(4),
            'v' => Waypoint(5),
            _ => panic!("invalid waypoint {}", c),
        }
    }
}

pub struct Day2 {
    instructions: Vec<Waypoint>,
}

impl Add for Waypoint {
    type Output = i8;

    fn add(self, rhs: Self) -> Self::Output {
        let d = self.0 - rhs.0;
        if d > 0 {
            d
        } else if d == 0 {
            6
        } else {
            // d<0
            d + 6
        }
    }
}

impl Day for Day2 {
    fn new(input: &str) -> Self {
        let instructions = input.chars().map(Waypoint::new).collect();
        Self { instructions }
    }

    fn solve0(&self) -> impl Solution {
        let mut steps = 0;
        let mut current = Waypoint(0);
        #[allow(clippy::needless_range_loop)]
        for i in 0..self.instructions.len() {
            let next = self.instructions[i];
            let d = next + current;
            steps += d as i64;
            current = next;
        }
        steps
    }

    fn solve1(&self) -> impl Solution {
        let mut instructions: [i64; 6] = [0; 6];
        for i in &self.instructions {
            instructions[i.0 as usize] += 1;
        }
        println!("{:?}", instructions);

        let mut steps = 0;
        let mut current = Waypoint(0);
        while instructions.iter().sum::<i64>() > 0 {
            // calc next move
            let mut max: Waypoint = Waypoint(0);
            let mut max_d = 0;
            for i in 0..6 {
                let next = Waypoint(i);
                if instructions[i as usize] == 0 {
                    continue;
                }
                let d = next + current;
                if d > max_d {
                    max = next;
                    max_d = d;
                }
            }

            // move
            steps += max_d as i64;
            steps += (instructions[max.0 as usize] - 1) * 6;
            instructions[max.0 as usize] = 0;
            current = max;
        }

        steps
    }
}

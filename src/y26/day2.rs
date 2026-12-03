use std::ops::{Add, Sub};
use crate::day::Day;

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
        } else { // d<0
            d + 6
        }
    }
}

impl Day for Day2 {
    fn new(input: &str) -> Self {
        let instructions = input.chars().map(Waypoint::new).collect();
        Self { instructions }
    }

    fn solve0(&self) -> i64 {
        let mut steps = 0;
        let mut current = Waypoint(0);
        for i in 0..self.instructions.len(){
            let next = self.instructions[i];
            let d = next + current;
            steps += d as i64;
            current = next;
        }
        steps
    }

    fn solve1(&self) -> i64 {
        0
    }
}

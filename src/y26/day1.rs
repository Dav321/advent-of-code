use crate::day::{Day, Solution};
use std::str::FromStr;

pub struct Day1 {
    counts: [u16; 999],
}

impl Day for Day1 {
    fn new(input: &str) -> Self {
        let ids = input.lines().map(|s| u16::from_str(s).unwrap());
        let mut counts: [u16; 999] = [0; 999];
        for id in ids {
            let id = id as usize;
            counts[id] += 1;
        }
        Self { counts }
    }

    fn solve0(&self) -> impl Solution {
        // get max values
        let mut max: [usize; 3] = [0; 3];
        for id in 0..999 {
            for search_i in 0..3 {
                if max[search_i] == id {
                    break;
                }
                if self.counts[id] > self.counts[max[search_i]] {
                    // move back
                    for move_i in ((search_i + 1)..3).rev() {
                        max[move_i] = max[move_i - 1]
                    }
                    // set
                    max[search_i] = id;
                    break;
                }
            }
        }

        let mut res = 1;
        for i in max {
            res *= i;
        }
        res
    }

    fn solve1(&self) -> impl Solution {
        // get min values
        let mut min: [usize; 3] = [999; 3];
        for id in 0..999 {
            if self.counts[id] == 0 {
                continue;
            }
            for search_i in 0..3 {
                if min[search_i] == id {
                    break;
                }
                if min[search_i] == 999 || self.counts[id] < self.counts[min[search_i]] {
                    // move back
                    for move_i in ((search_i + 1)..3).rev() {
                        min[move_i] = min[move_i - 1]
                    }
                    // set
                    min[search_i] = id;
                    break;
                }
            }
        }

        let mut res = 1;
        for i in min {
            res *= i;
        }
        res
    }
}

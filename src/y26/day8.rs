use crate::day::{Day, Solution};

pub struct Day8 {
    seed: &'static str,
    index: usize,
    length: usize,
}

impl Day8 {
    fn pos(&self, mut pos: usize) -> usize {
        let seed_len = self.seed.len();

        while pos >= seed_len {
            let i = pos - self.seed.len();
            let block_index = (1 + (8 * i)).isqrt().div_ceil(2);
            let block_start = block_index * (block_index - 1) / 2;
            let block_index = block_index - 1;
            let block_offset = i - block_start;
            pos = 2 * block_index - block_offset;
        }

        pos
    }
}

impl Day for Day8 {
    fn new(input: &'static str) -> Self {
        let split = input.split_whitespace().collect::<Vec<_>>();
        let [_, s, _, _, i, _, _, l] = split.as_slice() else {
            panic!("invalid input")
        };

        Self {
            seed: *s,
            index: i.parse().unwrap(),
            length: l.parse().unwrap(),
        }
    }

    fn solve0(&self) -> impl Solution {
        let translate = self.seed.chars().collect::<Vec<_>>();
        let mut pass: Vec<u8> = Vec::new();
        for i in 0..self.seed.len() as u8 {
            pass.push(i);
        }

        let mut n = 0;
        while pass.len() < self.index + self.length {
            let other = &pass[n..=n + n];
            let mut other = Vec::from(other);
            other.reverse();
            pass.append(&mut other);
            n += 1;
        }

        let mut s = String::new();
        for i in self.index - 1..self.index + self.length - 1 {
            s.push_str(&format!("{}", translate[pass[i] as usize]));
        }
        s
    }

    fn solve1(&self) -> impl Solution {
        let translate = self.seed.chars().collect::<Vec<_>>();
        let start = 100000000000000 + self.index - 1;
        (start..start + self.length)
            .into_iter()
            .map(|i| translate[self.pos(i)])
            .collect::<String>()
    }
}

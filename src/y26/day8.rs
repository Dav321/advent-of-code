use crate::day::Day;

pub struct Day8 {
    seed: &'static str,
    index: usize,
    length: usize,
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

    fn solve0(&self) -> i64 {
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

        for i in self.index - 1..self.index + self.length - 1 {
            print!("{}", translate[pass[i] as usize]);
        }
        println!();
        -1
    }

    fn solve1(&self) -> i64 {
        0
    }
}

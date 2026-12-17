use crate::day::{Day, Solution};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
struct Color(u8);
impl From<char> for Color {
    fn from(c: char) -> Self {
        match c {
            '?' => Color(0),
            'r' => Color(1),
            'o' => Color(2),
            'y' => Color(3),
            'g' => Color(4),
            'b' => Color(5),
            'v' => Color(6),
            _ => panic!("invalid color {c}"),
        }
    }
}

pub struct Day4 {
    requirements: Vec<Vec<Color>>,
}

impl Day4 {
    fn min_cost(requirement: &[Color]) -> usize {
        'cost: for cost in 1.. {
            let mut constraints = vec!['?'.into(); cost];
            #[allow(clippy::needless_range_loop)]
            for i in 0..requirement.len() {
                let req = requirement[i];
                if req == '?'.into() {
                    continue;
                }

                let offset = i % cost;
                let constraint = constraints[offset];
                if constraint == '?'.into() {
                    constraints[offset] = req;
                } else if constraint != req {
                    continue 'cost;
                }
            }
            return cost;
        }
        unreachable!()
    }
}

impl Day for Day4 {
    fn new(input: &str) -> Self {
        let requirements = input
            .lines()
            .map(|l| l.chars().map(Color::from).collect())
            .collect();
        Self { requirements }
    }

    fn solve0(&self) -> impl Solution {
        self.requirements
            .iter()
            .map(|c| Self::min_cost(c))
            .sum::<usize>()
    }

    fn solve1(&self) -> impl Solution {
        let requirement: Vec<Color> = self.requirements.iter().flatten().copied().collect();
        Self::min_cost(&requirement)
    }
}

use crate::day::Day;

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

impl Day for Day4 {
    fn new(input: &str) -> Self {
        let requirements = input
            .lines()
            .map(|l| l.chars().map(Color::from).collect())
            .collect();
        Self { requirements }
    }

    fn solve0(&self) -> i64 {
        let mut res = 0;
        let mut constraints = [Color(0); 8];
        for requirement in &self.requirements {
            'cost: for cost in 1.. {
                constraints.fill(Color(0));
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
                res += cost as i64;
                break 'cost;
            }
        }
        res
    }

    fn solve1(&self) -> i64 {
        0
    }
}

use crate::day::Day;

#[derive(Copy, Clone, Eq, PartialEq, Default, Debug)]
struct Instruction {
    num: i64,
    cond: Option<i64>,
    /// instruction is sub
    sub: bool,
    /// cond is less than
    less: bool,
}

pub struct Day11 {
    instructions: Vec<Instruction>,
}

impl Day for Day11 {
    fn new(input: &str) -> Self {
        let instructions = input
            .lines()
            .map(|line| {
                let mut line = line.trim_prefix("acc = ");
                let mut instruction = Instruction::default();
                if let Some((rem, cond)) = line.split_once(" if ") {
                    line = rem;
                    let split = cond.trim_prefix("acc ").split(" ").collect::<Vec<_>>();
                    instruction.cond = match split.as_slice() {
                        [">", n] => {
                            instruction.less = false;
                            Some(n.parse().unwrap())
                        }
                        ["<", n] => {
                            instruction.less = true;
                            Some(n.parse().unwrap())
                        }
                        _ => panic!("invalid condition {cond}"),
                    };
                }
                let split = line.split(" ").collect::<Vec<_>>();
                instruction.num = match split.as_slice() {
                    ["acc", "+", n] => {
                        instruction.sub = false;
                        n.parse().unwrap()
                    }
                    [n, "-", "acc"] => {
                        instruction.sub = true;
                        n.parse().unwrap()
                    }
                    _ => panic!("invalid instruction {line}"),
                };
                instruction
            })
            .collect::<Vec<_>>();
        Self { instructions }
    }

    fn solve0(&self) -> i64 {
        let mut num = 2026;
        for instruction in &self.instructions {
            if let Some(cond) = instruction.cond
                && if instruction.less {
                    num >= cond
                } else {
                    num <= cond
                }
            {
                continue;
            }

            num = if instruction.sub {
                instruction.num - num
            } else {
                num + instruction.num
            }
        }
        num
    }

    fn solve1(&self) -> i64 {
        0
    }
}

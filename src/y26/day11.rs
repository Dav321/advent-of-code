use crate::day::{Day, Solution};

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

    fn solve0(&self) -> impl Solution {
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

    fn solve1(&self) -> impl Solution {
        let mut stack: Vec<(i64, i64)> = vec![(2026, 2026)];
        for instruction in self.instructions.iter().rev() {
            stack = stack
                .iter()
                .flat_map(|n| Self::calc_reverse(instruction, *n))
                .collect();
            stack.sort_unstable();
            stack = Self::combine_ranges(stack);
        }
        stack.iter().map(|(min, max)| max - min + 1).sum::<i64>()
    }
}

impl Day11 {
    fn calc_reverse(instruction: &Instruction, num: (i64, i64)) -> Vec<(i64, i64)> {
        let mut new = vec![];
        let origin = if instruction.sub {
            (-num.1 + instruction.num, -num.0 + instruction.num)
        } else {
            (num.0 - instruction.num, num.1 - instruction.num)
        };
        if let Some(cond) = instruction.cond {
            if let Some(n) = Self::is_cond(origin, (cond + 1, cond - 1), instruction.less) {
                new.push(n);
            }
            if let Some(n) = Self::is_cond(num, (cond, cond), !instruction.less) {
                new.push(n);
            }
        } else {
            new.push(origin);
        }
        new
    }

    #[inline]
    fn is_cond(num: (i64, i64), cond: (i64, i64), less: bool) -> Option<(i64, i64)> {
        let (min, max) = if less {
            (num.0, num.1.min(cond.1))
        } else {
            (num.0.max(cond.0), num.1)
        };
        (min <= max).then_some((min, max))
    }

    fn combine_ranges(stack: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
        let mut new: Vec<(i64, i64)> = Vec::with_capacity(stack.len());
        for num in stack {
            if let Some(last) = new.last_mut()
                && num.0 <= last.1 + 1
            {
                last.1 = num.1.max(last.1);
            } else {
                new.push(num);
            }
        }
        new
    }
}

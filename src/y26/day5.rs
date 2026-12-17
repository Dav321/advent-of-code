use crate::day::{Day, Solution};
use std::collections::BTreeSet;

#[derive(Copy, Clone, Debug)]
enum Button {
    Append(char),
    Multiply(u32),
    Divide(u32),
    Replace(char, char),
    Octal,
    Backspace,
}

pub struct Day5 {
    buttons: Vec<Button>,
}

impl Day5 {
    fn walk(&self, num: u32, set: &mut BTreeSet<u32>, depth: u8) {
        set.insert(num);
        if depth == 3 {
            return;
        }
        for button in &self.buttons {
            self.walk(Self::press(num, *button), set, depth + 1);
        }
    }

    fn walk2(&self, num: u32, set: &mut BTreeSet<u32>) {
        if num > 9999 || set.contains(&num) {
            return;
        }
        set.insert(num);
        for button in &self.buttons {
            self.walk2(Self::press(num, *button), set);
        }
    }

    fn press(num: u32, btn: Button) -> u32 {
        match btn {
            Button::Append(c) => {
                let mut s = num.to_string();
                s.push(c);
                s.parse().unwrap()
            }
            Button::Multiply(n) => num * n,
            Button::Divide(n) => num / n,
            Button::Replace(a, b) => {
                let mut s = num.to_string();
                s = s.replace(a, &b.to_string());
                s.parse().unwrap()
            }
            Button::Octal => {
                let s = format!("{:o}", num);
                s.parse().unwrap()
            }
            Button::Backspace => {
                if num < 10 {
                    0
                } else {
                    let mut s = num.to_string();
                    s.pop();
                    s.parse().unwrap()
                }
            }
        }
    }
}

impl Day for Day5 {
    fn new(input: &str) -> Self {
        let mut buttons = Vec::new();
        for mut button in input.split(" ") {
            button = button.strip_circumfix("[", "]").expect("Invalid button []");
            let btn = match button {
                x if x.len() == 1 => Button::Append(x.chars().next().unwrap()),
                x if x.starts_with("*") => Button::Multiply(x.trim_prefix('*').parse().unwrap()),
                x if x.starts_with("/") => Button::Divide(x.trim_prefix('/').parse().unwrap()),
                x if x.contains("->") => {
                    Button::Replace(x.chars().next().unwrap(), x.chars().nth(3).unwrap())
                }
                x if x.starts_with('o') => Button::Octal,
                x if x.starts_with('b') => Button::Backspace,
                _ => panic!("Invalid button {}", button),
            };
            buttons.push(btn);
        }

        Self { buttons }
    }

    fn solve0(&self) -> impl Solution {
        let mut numbers = BTreeSet::new();
        self.walk(0, &mut numbers, 0);
        numbers.into_iter().sum::<u32>()
    }

    fn solve1(&self) -> impl Solution {
        let mut numbers = BTreeSet::new();
        self.walk2(0, &mut numbers);
        numbers.into_iter().sum::<u32>()
    }
}

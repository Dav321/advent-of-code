use crate::day::Day;
use crate::y26::day4::Day4 as CurrentDay;

const INPUT: &'static str = include_str!("../../input.txt");

pub fn run() {
    let day = CurrentDay::new(include_str!("../../input.txt"));
    let p0 = day.solve0();
    let p1 = day.solve1();
    println!("Results: {:?} : {:?}", p0, p1);
}

pub fn test() {
    let day = CurrentDay::new(include_str!("../../test.txt"));
    let p0 = day.solve0();
    let p1 = day.solve1();
    println!("Test Results: {:?} : {:?}", p0, p1);
}

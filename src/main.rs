use crate::day::Day;
use y26::day12::Day12 as CurrentDay;

mod day;
#[allow(unused, dead_code)]
mod template;
#[allow(unused)]
mod utils;
#[allow(unused)]
mod y25;
#[allow(unused)]
mod y26;

fn main() {
    let day = CurrentDay::new(include_str!("../input.txt"));
    let p0 = day.solve0();
    let p1 = day.solve1();
    println!("Results: {:?} : {:?}", p0, p1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        let day = CurrentDay::new(include_str!("../test.txt"));
        let p0 = day.solve0();
        let p1 = day.solve1();
        println!("Test Results: {:?} : {:?}", p0, p1);
    }
}

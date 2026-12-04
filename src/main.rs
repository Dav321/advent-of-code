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
    y26::y26::run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day() {
        y26::y26::test();
    }
}

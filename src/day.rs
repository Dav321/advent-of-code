#[allow(unused)]
pub trait Day {
    fn new(input: &'static str) -> Self;
    fn solve0(&self) -> impl Solution;
    fn solve1(&self) -> impl Solution;
}

pub trait Solution {
    fn print(self);
}

macro_rules! print_solution {
    ($($typ: ty),+) => {
        $(
            impl Solution for $typ {
                fn print(self) {
                    print!("{}", self)
                }
            }
        )+
    };
}

print_solution!(bool);

print_solution!(i8);
print_solution!(u8);
print_solution!(i16);
print_solution!(u16);
print_solution!(i32);
print_solution!(u32);
print_solution!(i64);
print_solution!(u64);
print_solution!(i128);
print_solution!(u128);
print_solution!(isize);
print_solution!(usize);

print_solution!(char);
print_solution!(&str);
print_solution!(String);

print_solution!(!);

use std::fmt;
use std::ops::{
    Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

/// 2d Vector
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Vec2d<T> {
    pub x: T,
    pub y: T,
}

impl<T> Vec2d<T> {
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Vec2d<U> {
        Vec2d::new(f(self.x), f(self.y))
    }
}

impl<T: Copy + Add<Output = T> + Mul<Output = T>> Vec2d<T> {
    pub fn dot(self, rhs: Self) -> T {
        self.x * rhs.x + self.y * rhs.y
    }
}

impl<T: PartialOrd> Vec2d<T> {
    pub fn out_of_bounds(&self, min: Vec2d<T>, max: Vec2d<T>) -> bool {
        if min.x > max.x || min.y > max.y {
            panic!("lower bound greater than upper bound");
        } else if self.x < min.x || self.y > max.x {
            true
        } else if self.y < min.y || self.y > max.y {
            true
        } else {
            false
        }
    }
}

impl<T: Copy> Vec2d<T> {
    pub fn inverse(&self) -> Vec2d<T> {
        Vec2d::new(self.y, self.x)
    }
}

macro_rules! impl_float {
    ($($t:ty),*) => {$(
        impl Vec2d<$t> {
            pub fn length(self) -> $t {
                self.x.hypot(self.y)
            }

            pub fn normalized(self) -> Option<Self> {
                let len = self.length();
                (len > 0.0 && len.is_finite()).then(|| self / len)
            }

            pub fn distance(self, other: Self) -> $t {
                (self - other).length()
            }
        }
    )*};
}

impl_float!(f32, f64);

macro_rules! impl_binop {
    ($Op:ident, $op:ident, $OpAssign:ident, $op_assign:ident) => {
        // \/ Vector ops
        impl<T: $Op<Output = T>> $Op for Vec2d<T> {
            type Output = Vec2d<T>;
            fn $op(self, rhs: Self) -> Self::Output {
                Vec2d::new(self.x.$op(rhs.x), self.y.$op(rhs.y))
            }
        }

        impl<T: Copy + $Op<Output = T>> $Op<&Vec2d<T>> for Vec2d<T> {
            type Output = Vec2d<T>;
            fn $op(self, rhs: &Vec2d<T>) -> Self::Output {
                self.$op(*rhs)
            }
        }

        impl<T: Copy + $Op<Output = T>> $Op<Vec2d<T>> for &Vec2d<T> {
            type Output = Vec2d<T>;
            fn $op(self, rhs: Vec2d<T>) -> Self::Output {
                (*self).$op(rhs)
            }
        }

        impl<T: Copy + $Op<Output = T>> $Op<&Vec2d<T>> for &Vec2d<T> {
            type Output = Vec2d<T>;
            fn $op(self, rhs: &Vec2d<T>) -> Self::Output {
                (*self).$op(*rhs)
            }
        }

        // \/ Scalar ops
        impl<T: Copy + $Op<Output = T>> $Op<T> for Vec2d<T> {
            type Output = Vec2d<T>;
            fn $op(self, rhs: T) -> Self::Output {
                Vec2d::new(self.x.$op(rhs), self.y.$op(rhs))
            }
        }

        impl<T: Copy + $Op<Output = T>> $Op<&T> for Vec2d<T> {
            type Output = Vec2d<T>;
            fn $op(self, rhs: &T) -> Self::Output {
                self.$op(*rhs)
            }
        }

        impl<T: Copy + $Op<Output = T>> $Op<T> for &Vec2d<T> {
            type Output = Vec2d<T>;
            fn $op(self, rhs: T) -> Self::Output {
                (*self).$op(rhs)
            }
        }

        impl<T: Copy + $Op<Output = T>> $Op<&T> for &Vec2d<T> {
            type Output = Vec2d<T>;
            fn $op(self, rhs: &T) -> Self::Output {
                (*self).$op(*rhs)
            }
        }

        // vec = vec
        impl<T: $OpAssign> $OpAssign for Vec2d<T> {
            fn $op_assign(&mut self, rhs: Self) {
                self.x.$op_assign(rhs.x);
                self.y.$op_assign(rhs.y);
            }
        }

        impl<T: Copy + $OpAssign> $OpAssign<&Vec2d<T>> for Vec2d<T> {
            fn $op_assign(&mut self, rhs: &Vec2d<T>) {
                self.$op_assign(*rhs);
            }
        }

        // vec = scal
        impl<T: Copy + $OpAssign> $OpAssign<T> for Vec2d<T> {
            fn $op_assign(&mut self, rhs: T) {
                self.x.$op_assign(rhs);
                self.y.$op_assign(rhs);
            }
        }

        impl<T: Copy + $OpAssign> $OpAssign<&T> for Vec2d<T> {
            fn $op_assign(&mut self, rhs: &T) {
                self.$op_assign(*rhs);
            }
        }
    };
}

impl_binop!(Add, add, AddAssign, add_assign);
impl_binop!(Sub, sub, SubAssign, sub_assign);
impl_binop!(Mul, mul, MulAssign, mul_assign);
impl_binop!(Div, div, DivAssign, div_assign);
impl_binop!(Rem, rem, RemAssign, rem_assign);

// Extra impls to allow scalars on the left hand side
macro_rules! impl_scalar_lhs {
    ($($t:ty),*) => {$(
        impl Mul<Vec2d<$t>> for $t {
            type Output = Vec2d<$t>;
            fn mul(self, rhs: Vec2d<$t>) -> Self::Output {
                Vec2d::new(self * rhs.x, self * rhs.y)
            }
        }

        impl Mul<&Vec2d<$t>> for $t {
            type Output = Vec2d<$t>;
            fn mul(self, rhs: &Vec2d<$t>) -> Self::Output {
                self * *rhs
            }
        }

        impl Mul<Vec2d<$t>> for &$t {
            type Output = Vec2d<$t>;
            fn mul(self, rhs: Vec2d<$t>) -> Self::Output {
                *self * rhs
            }
        }

        impl Mul<&Vec2d<$t>> for &$t {
            type Output = Vec2d<$t>;
            fn mul(self, rhs: &Vec2d<$t>) -> Self::Output {
                *self * *rhs
            }
        }
    )*};
}

impl_scalar_lhs!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
);

//Negations
impl<T: Neg<Output = T>> Neg for Vec2d<T> {
    type Output = Vec2d<T>;
    fn neg(self) -> Self::Output {
        Vec2d::new(-self.x, -self.y)
    }
}

impl<T: Copy + Neg<Output = T>> Neg for &Vec2d<T> {
    type Output = Vec2d<T>;
    fn neg(self) -> Self::Output {
        -*self
    }
}

// conversion from other data types
impl<T> From<(T, T)> for Vec2d<T> {
    fn from((x, y): (T, T)) -> Self {
        Self::new(x, y)
    }
}

impl<T> From<[T; 2]> for Vec2d<T> {
    fn from([x, y]: [T; 2]) -> Self {
        Self::new(x, y)
    }
}

impl<T> From<Vec2d<T>> for (T, T) {
    fn from(v: Vec2d<T>) -> Self {
        (v.x, v.y)
    }
}

impl<T> From<Vec2d<T>> for [T; 2] {
    fn from(v: Vec2d<T>) -> Self {
        [v.x, v.y]
    }
}

// pretty printing
impl<T: fmt::Display> fmt::Display for Vec2d<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(")?;
        self.x.fmt(f)?;
        f.write_str(", ")?;
        self.y.fmt(f)?;
        f.write_str(")")?;
        Ok(())
    }
}

//equality
impl<T: PartialEq> PartialEq<&Vec2d<T>> for Vec2d<T> {
    fn eq(&self, other: &&Vec2d<T>) -> bool {
        *self == **other
    }
}

impl<T: PartialEq> PartialEq<Vec2d<T>> for &Vec2d<T> {
    fn eq(&self, other: &Vec2d<T>) -> bool {
        **self == *other
    }
}

impl<T: PartialEq> PartialEq<(T, T)> for Vec2d<T> {
    fn eq(&self, other: &(T, T)) -> bool {
        self.x == other.0 && self.y == other.1
    }
}

impl<T: PartialEq> PartialEq<Vec2d<T>> for (T, T) {
    fn eq(&self, other: &Vec2d<T>) -> bool {
        other == self
    }
}

impl<T: PartialEq> PartialEq<[T; 2]> for Vec2d<T> {
    fn eq(&self, other: &[T; 2]) -> bool {
        self.x == other[0] && self.y == other[1]
    }
}

impl<T: PartialEq> PartialEq<Vec2d<T>> for [T; 2] {
    fn eq(&self, other: &Vec2d<T>) -> bool {
        other == self
    }
}

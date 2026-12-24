enable i64

use std::ops::{Add, AddAssign, BitAnd, BitOr, BitXor, Div, Mul, MulAssign, Neg, Rem, Shl, Shr, Sub, SubAssign}

pub trait Whole:
    Copy
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + Neg<Output = Self>
    + Shl<u32, Output = Self>
    + Shr<u32, Output = Self>
    + BitAnd<Output = Self>
    + BitOr<Output = Self>
    + BitXor<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
{
    fn of(n: i64) -> Self
    fn whole(self) -> i64
    fn abs(self) -> Self
    fn min(self, other: Self) -> Self
    fn max(self, other: Self) -> Self
}

impl Whole for i64 {
    fn of(n: i64) -> Self {
        n
    }

    fn whole(self) -> i64 {
        self
    }

    fn abs(self) -> Self {
        i64::abs(self)
    }

    fn min(self, other: Self) -> Self {
        Ord::min(self, other)
    }

    fn max(self, other: Self) -> Self {
        Ord::max(self, other)
    }
}

pub trait Real:
    Copy
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
{
    fn of(x: f64) -> Self
    fn real(self) -> f64
    fn sqrt(self) -> Self
}

impl Real for f64 {
    fn of(x: f64) -> Self {
        x
    }

    fn real(self) -> f64 {
        self
    }

    fn sqrt(self) -> Self {
        f64::sqrt(self)
    }
}

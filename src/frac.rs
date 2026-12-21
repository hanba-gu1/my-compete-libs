use std::ops::{Add, Div, Mul, Sub};

use num_integer::Integer;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Frac {
    nume: i64,
    deno: i64,
}
impl Frac {
    pub fn new(mut nume: i64, mut deno: i64) -> Self {
        assert_ne!(deno, 0, "deno must not be 0");
        if nume == 0 {
            Self { nume: 0, deno: 1 }
        } else {
            let gcd = nume.gcd(&deno);
            if deno < 0 {
                nume *= -1;
                deno *= -1;
            }
            nume /= gcd;
            deno /= gcd;
            Self { nume, deno }
        }
    }
    pub const fn nume(&self) -> i64 {
        self.nume
    }
    pub const fn deno(&self) -> i64 {
        self.deno
    }
}
impl PartialOrd for Frac {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Frac {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        i64::cmp(&(self.nume * other.deno), &(other.nume * self.deno))
    }
}
impl PartialEq<i64> for Frac {
    fn eq(&self, other: &i64) -> bool {
        self.eq(&Self::from(*other))
    }
}
impl PartialOrd<i64> for Frac {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&Self::from(*other)))
    }
}
impl From<i64> for Frac {
    fn from(value: i64) -> Self {
        Self::new(value, 1)
    }
}
impl Add for Frac {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(
            self.nume * rhs.deno + rhs.nume * self.deno,
            self.deno * rhs.deno,
        )
    }
}
impl Sub for Frac {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(
            self.nume * rhs.deno - rhs.nume * self.deno,
            self.deno * rhs.deno,
        )
    }
}
impl Mul for Frac {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(self.nume * rhs.nume, self.deno * rhs.deno)
    }
}
impl Div for Frac {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Self::new(self.nume * rhs.deno, self.deno * rhs.nume)
    }
}
impl Default for Frac {
    fn default() -> Self {
        Self::new(0, 1)
    }
}
impl num_traits::Zero for Frac {
    fn zero() -> Self {
        Self::new(0, 1)
    }
    fn is_zero(&self) -> bool {
        self.eq(&0)
    }
}
impl num_traits::ConstZero for Frac {
    const ZERO: Self = Self { nume: 0, deno: 1 };
}
impl num_traits::One for Frac {
    fn one() -> Self {
        Self::new(1, 1)
    }
    fn is_one(&self) -> bool {
        self.eq(&1)
    }
}
impl num_traits::ConstOne for Frac {
    const ONE: Self = Self { nume: 1, deno: 1 };
}

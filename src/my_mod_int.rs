use std::{
    fmt::{Debug, Display},
    hash::Hash,
    iter::{Product, Sum},
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

use ac_library::{Mod998244353, Mod1000000007, Modulus, RemEuclidU32, StaticModInt};

pub type ModInt998244353 = MyStaticModInt<Mod998244353>;
pub type ModInt1000000007 = MyStaticModInt<Mod1000000007>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MyStaticModInt<M>(StaticModInt<M>);
impl<M: Modulus> MyStaticModInt<M> {
    pub fn new<T: RemEuclidU32>(val: T) -> Self {
        Self(StaticModInt::<M>::new(val))
    }
    pub fn val(&self) -> u32 {
        self.0.val()
    }
    pub fn pow(&self, n: u64) -> Self {
        Self(self.0.pow(n))
    }
}
impl<M: Modulus> Hash for MyStaticModInt<M> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.val().hash(state);
    }
}
impl<M: Modulus> Display for MyStaticModInt<M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl<M: Modulus> Debug for MyStaticModInt<M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
impl<M: Modulus> Neg for MyStaticModInt<M> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self(-self.0)
    }
}

macro_rules! impl_op_assign {
    ($trait:ident $fn:ident) => {
        impl<M: Modulus> $trait<Self> for MyStaticModInt<M> {
            fn $fn(&mut self, rhs: Self) { self.0.$fn(rhs.0) }
        }
        impl<M: Modulus> $trait<&Self> for MyStaticModInt<M> {
            fn $fn(&mut self, rhs: &Self) { self.0.$fn(rhs.0) }
        }
        impl<M: Modulus, T: RemEuclidU32> $trait<T> for MyStaticModInt<M> {
            fn $fn(&mut self, rhs: T) { self.0.$fn(rhs) }
        }
    };
}

impl_op_assign!(AddAssign add_assign);
impl_op_assign!(SubAssign sub_assign);
impl_op_assign!(MulAssign mul_assign);
impl_op_assign!(DivAssign div_assign);

macro_rules! impl_op {
    ($trait:ident $fn:ident) => {
        impl<M: Modulus> $trait<Self> for MyStaticModInt<M> {
            type Output = Self;
            fn $fn(self, rhs: Self) -> Self::Output { Self(self.0.$fn(rhs.0)) }
        }
        impl<M: Modulus> $trait<&Self> for MyStaticModInt<M> {
            type Output = Self;
            fn $fn(self, rhs: &Self) -> Self::Output { Self(self.0.$fn(rhs.0)) }
        }
        impl<M: Modulus, T: RemEuclidU32> $trait<T> for MyStaticModInt<M> {
            type Output = Self;
            fn $fn(self, rhs: T) -> Self::Output { Self(self.0.$fn(rhs)) }
        }
        impl<M: Modulus> $trait<MyStaticModInt<M>> for &MyStaticModInt<M> {
            type Output = MyStaticModInt<M>;
            fn $fn(self, rhs: MyStaticModInt<M>) -> Self::Output { MyStaticModInt::<M>(self.0.$fn(rhs.0)) }
        }
        impl<M: Modulus> $trait<&MyStaticModInt<M>> for &MyStaticModInt<M> {
            type Output = MyStaticModInt<M>;
            fn $fn(self, rhs: &MyStaticModInt<M>) -> Self::Output { MyStaticModInt::<M>(self.0.$fn(rhs.0)) }
        }
        impl<M: Modulus, T: RemEuclidU32> $trait<T> for &MyStaticModInt<M> {
            type Output = MyStaticModInt<M>;
            fn $fn(self, rhs: T) -> Self::Output { MyStaticModInt::<M>(self.0.$fn(rhs)) }
        }
    };
}

impl_op!(Add add);
impl_op!(Sub sub);
impl_op!(Mul mul);
impl_op!(Div div);

impl<M: Modulus, T: RemEuclidU32 + Clone> PartialEq<T> for MyStaticModInt<M> {
    fn eq(&self, other: &T) -> bool {
        self.0 == other.clone().into()
    }
}
impl<M: Modulus> PartialOrd for MyStaticModInt<M> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl<M: Modulus> Ord for MyStaticModInt<M> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.val().cmp(&other.0.val())
    }
}

impl<M: Modulus> num_traits::Zero for MyStaticModInt<M> {
    fn zero() -> Self {
        Self::new(0)
    }
    fn is_zero(&self) -> bool {
        *self == Self::zero()
    }
}
impl<M: Modulus> num_traits::One for MyStaticModInt<M> {
    fn one() -> Self {
        Self::new(1)
    }
    fn is_one(&self) -> bool {
        *self == Self::one()
    }
}

impl<M: Modulus> Sum for MyStaticModInt<M> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.into_iter().fold(Self::new(0), |acc, x| acc + x)
    }
}
impl<M: Modulus> Product for MyStaticModInt<M> {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.into_iter().fold(Self::new(1), |acc, x| acc * x)
    }
}
impl<M: Modulus> proconio::__Readable for MyStaticModInt<M> {
    type Output = Self;
    fn read<R: std::io::prelude::BufRead, S: proconio::source::Source<R>>(
        source: &mut S,
    ) -> Self::Output {
        Self::new(proconio::read_value!(from source, i64))
    }
}

use std::ops::{BitAnd, Shr, ShrAssign};

pub trait Bit:
    Sized
    + BitAnd<Output = Self>
    + Eq
    + Copy
    + Shr<u8, Output = Self>
    + ShrAssign<u8>
    + num_traits::Unsigned
{
    fn bit<P>(self, pos: P) -> bool
    where
        Self: Shr<P, Output = Self>,
    {
        (self >> pos) & Self::one() == Self::one()
    }
    fn bits(self) -> Bits<Self> {
        Bits::new(self)
    }
    fn popcount(self) -> usize {
        self.bits().filter(|b| *b).count()
    }
}

macro_rules! impl_trait {
    ($trait:ident for $($ty:ty),*) => {
        $(impl $trait for $ty {})*
    };
}
impl_trait!(Bit for u8, u16, u32, u64, u128, usize);

#[derive(Debug, Clone)]
pub struct Bits<T: Bit> {
    n: T,
}
impl<T: Bit> Bits<T> {
    fn new(n: T) -> Self {
        Self { n }
    }
}
impl<T: Bit> Iterator for Bits<T> {
    type Item = bool;
    fn next(&mut self) -> Option<Self::Item> {
        if self.n == T::zero() {
            return None;
        }
        let ret = self.n & T::one() == T::one();
        self.n >>= 1;
        Some(ret)
    }
}

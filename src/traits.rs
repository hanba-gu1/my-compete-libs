use std::{
    cmp::Ordering,
    fmt::{Debug, Display},
};

use super::slice_ext::SliceExt;

pub trait OrdAssign
where
    Self: PartialOrd + Sized,
{
    fn chmax(&mut self, other: Self) -> bool {
        if other > *self {
            *self = other;
            true
        } else {
            false
        }
    }
    fn chmin(&mut self, other: Self) -> bool {
        if other < *self {
            *self = other;
            true
        } else {
            false
        }
    }
}
impl<T: PartialOrd + Sized> OrdAssign for T {}

pub trait OptionExt<T> {
    fn insert_max(&mut self, other: T) -> bool
    where
        T: PartialOrd;
    fn insert_min(&mut self, other: T) -> bool
    where
        T: PartialOrd;
    fn tuple_and<U>(self, other: Option<U>) -> Option<(T, U)>;
}
impl<T> OptionExt<T> for Option<T> {
    fn insert_max(&mut self, other: T) -> bool
    where
        T: PartialOrd,
    {
        match self {
            Some(s) => s.chmax(other),
            None => {
                *self = Some(other);
                true
            }
        }
    }
    fn insert_min(&mut self, other: T) -> bool
    where
        T: PartialOrd,
    {
        match self {
            Some(s) => s.chmin(other),
            None => {
                *self = Some(other);
                true
            }
        }
    }
    fn tuple_and<U>(self, other: Option<U>) -> Option<(T, U)> {
        match (self, other) {
            (Some(s), Some(other)) => Some((s, other)),
            _ => None,
        }
    }
}

pub trait BoolExt {
    fn then_or<T>(&self, then: T, or: T) -> T;
    fn yesno(&self) -> &'static str;
    fn print_yesno(&self);
    fn print_yesno_exit(&self);
    fn flip(&mut self);
}
impl BoolExt for bool {
    fn then_or<T>(&self, then: T, or: T) -> T {
        if *self { then } else { or }
    }
    fn yesno(&self) -> &'static str {
        self.then_or("Yes", "No")
    }
    fn print_yesno(&self) {
        println!("{}", self.yesno())
    }
    fn print_yesno_exit(&self) {
        crate::println_exit!("{}", self.yesno())
    }
    fn flip(&mut self) {
        *self = !*self
    }
}

pub trait Reversed<T: Ord>: Sized + AsMut<[T]> {
    fn reversed(mut self) -> Self {
        self.as_mut().reverse();
        self
    }
}
impl<T: Ord, V: AsMut<[T]>> Reversed<T> for V {}

pub trait Sorted<T: Ord>: Sized + AsMut<[T]> {
    fn sorted(mut self) -> Self {
        self.as_mut().sort();
        self
    }
    fn sorted_by(mut self, cmp: impl FnMut(&T, &T) -> Ordering) -> Self {
        self.as_mut().sort_by(cmp);
        self
    }
    fn sorted_by_key<K: Ord>(mut self, cmp: impl FnMut(&T) -> K) -> Self {
        self.as_mut().sort_by_key(cmp);
        self
    }
    fn rev_sorted(mut self) -> Self {
        self.as_mut().rev_sort();
        self
    }
}
impl<T: Ord, V: AsMut<[T]>> Sorted<T> for V {}

pub trait Print: Display {
    fn print(&self) {
        print!("{self}");
    }
    fn println(&self) {
        println!("{self}");
    }
    fn eprint(&self) {
        #[cfg(debug_assertions)]
        eprint!("{self}");
    }
    fn eprintln(&self) {
        #[cfg(debug_assertions)]
        eprintln!("{self}");
    }
}
impl<T: Display> Print for T {}

pub trait DebugPrint: Debug {
    fn dprint(&self) {
        #[cfg(debug_assertions)]
        eprint!("{self:?}");
    }
    fn dprintln(&self) {
        #[cfg(debug_assertions)]
        eprintln!("{self:?}");
    }
}
impl<T: Debug> DebugPrint for T {}

pub trait CharsToString {
    fn to_string(&self) -> String;
}
impl CharsToString for [char] {
    fn to_string(&self) -> String {
        self.iter().collect()
    }
}

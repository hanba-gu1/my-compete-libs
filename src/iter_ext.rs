use std::{
    collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque}, fmt::Display, ops::AddAssign,
};

use itertools::Itertools;
use num_integer::Integer;
use num_traits::{One, Zero};

macro_rules! impl_collect {
    ($fn_name:ident $(<$($generics:ident),*>)?, $to_type:ty) => {
        fn $fn_name $(<$($generics),*>)? (self) -> $to_type
        where
            $to_type: FromIterator<Self::Item>,
        {
            self.collect()
        }
    };
}

impl<T: Iterator> IterExt for T {}
pub trait IterExt: Iterator + Sized {
    fn space_separate_print(mut self)
    where
        Self::Item: Display,
    {
        println!("{}", self.join(" "));
    }
    fn line_separate_print(mut self)
    where
        Self::Item: Display,
    {
        println!("{}", self.join("\n"));
    }
    fn gcd(self) -> Option<Self::Item>
    where
        Self::Item: Integer,
    {
        self.reduce(|acc, e| acc.gcd(&e))
    }
    fn lcm(self) -> Self::Item
    where
        Self::Item: Integer + One,
    {
        self.fold(Self::Item::one(), |acc, e| acc.lcm(&e))
    }
    fn exclusive_prefix_sum(self) -> impl Iterator<Item = Self::Item>
    where
        Self::Item: Zero + AddAssign + Clone,
    {
        std::iter::once(Self::Item::zero()).chain(self.inclusive_prefix_sum())
    }
    fn inclusive_prefix_sum(self) -> impl Iterator<Item = Self::Item>
    where
        Self::Item: Zero + AddAssign + Clone,
    {
        self.scan(Self::Item::zero(), |acc, e| {
            *acc += e;
            Some(acc.clone())
        })
    }

    impl_collect!(collect_vec_deque<T>, VecDeque<T>);
    impl_collect!(collect_hset<T>, HashSet<T>);
    impl_collect!(collect_hmap<K, V>, HashMap<K, V>);
    impl_collect!(collect_bset<T>, BTreeSet<T>);
    impl_collect!(collect_bmap<K, V>, BTreeMap<K, V>);
    impl_collect!(collect_bheap<T>, BinaryHeap<T>);
    impl_collect!(collect_string, String);
}

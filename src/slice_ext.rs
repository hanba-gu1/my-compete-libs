use std::{collections::{BTreeMap, BTreeSet}, iter::FusedIterator};

pub trait SliceExt<T> {
    fn rev_sort(&mut self)
    where
        T: Ord;
    fn get_elem<Idx: TryInto<usize>>(&self, index: Idx) -> Option<&T>;
    fn array_windows<const N: usize>(&self) -> ArrayWindows<'_, T, N>;
    fn front_binary_search(&self, is_ok: impl FnMut(&T) -> bool) -> usize;
    fn back_binary_search(&self, is_ok: impl FnMut(&T) -> bool) -> usize;
    fn compress(&self) -> Vec<usize> where T: Ord;
}
impl<T> SliceExt<T> for [T] {
    fn rev_sort(&mut self)
    where
        T: Ord,
    {
        self.sort_by(|l, r| r.cmp(l));
    }
    fn get_elem<Idx: TryInto<usize>>(&self, index: Idx) -> Option<&T> {
        let index: usize = index.try_into().ok()?;
        self.get(index)
    }
    #[inline]
    fn array_windows<const N: usize>(&self) -> ArrayWindows<'_, T, N> {
        ArrayWindows::new(self)
    }
    fn front_binary_search(&self, mut is_ok: impl FnMut(&T) -> bool) -> usize {
        let mut ok = 0;
        let mut ng = self.len();
        while ok + 1 < ng {
            let mid = ok + (ng - ok) / 2;
            if is_ok(&self[mid]) {
                ok = mid;
            } else {
                ng = mid;
            }
        }
        ok
    }
    fn back_binary_search(&self, mut is_ok: impl FnMut(&T) -> bool) -> usize {
        let mut ng = None;
        let mut ok = self.len() - 1;
        while ok > 0 && ng.is_none_or(|ng| ng + 1 < ok) {
            let mid = if let Some(ng) = ng {
                ng + (ok - ng) / 2
            } else {
                (ok - 1) / 2
            };
            if is_ok(&self[mid]) {
                ok = mid;
            } else {
                ng = Some(mid);
            }
        }
        ok
    }
    fn compress(&self) -> Vec<usize> where T: Ord {
        let set: BTreeSet<_> = self.iter().collect();
        let map: BTreeMap<_, _> = set.into_iter().zip(0usize..).collect();
        self.iter().map(|v| map[&v]).collect()
    }
}

#[derive(Debug, Clone)]
pub struct ArrayWindows<'a, T, const N: usize> {
    slice: &'a [T],
}
impl<'a, T, const N: usize> ArrayWindows<'a, T, N> {
    fn new(slice: &'a [T]) -> Self {
        const { assert!(N > 0) }
        Self { slice }
    }
}
impl<'a, T, const N: usize> Iterator for ArrayWindows<'a, T, N> {
    type Item = &'a [T; N];
    fn next(&mut self) -> Option<Self::Item> {
        if self.slice.len() < N {
            None
        } else {
            let ret = self.slice[..N].try_into().unwrap();
            self.slice = &self.slice[1..];
            Some(ret)
        }
    }
    fn count(self) -> usize
    where
        Self: Sized,
    {
        self.len()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();
        (len, Some(len))
    }
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        if self.len() < n + 1 {
            self.slice = &[];
            None
        } else {
            self.slice = &self.slice[n..];
            self.next()
        }
    }
}
impl<'a, T, const N: usize> ExactSizeIterator for ArrayWindows<'a, T, N> {
    fn len(&self) -> usize {
        self.slice.len().saturating_sub(N - 1)
    }
}
impl<'a, T, const N: usize> DoubleEndedIterator for ArrayWindows<'a, T, N> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.slice.len() < N {
            None
        } else {
            let ret = self.slice[self.slice.len() - N..].try_into().unwrap();
            self.slice = &self.slice[..self.slice.len() - 1];
            Some(ret)
        }
    }
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        if self.len() < n + 1 {
            self.slice = &[];
            None
        } else {
            self.slice = &self.slice[..self.slice.len() - n];
            self.next_back()
        }
    }
}
impl<'a, T, const N: usize> FusedIterator for ArrayWindows<'a, T, N> {}

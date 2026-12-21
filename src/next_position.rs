use itertools::iproduct;

use crate::traits::OptionExt;

pub trait NextPos {
    fn dir4(self) -> Vec<(usize, usize)>;
    fn dir8(self) -> Vec<(usize, usize)>;
}
impl NextPos for (usize, usize) {
    fn dir4(self) -> Vec<(usize, usize)> {
        let (x, y) = self;
        [
            (x.checked_sub(1), Some(y)),
            (Some(x + 1), Some(y)),
            (Some(x), y.checked_sub(1)),
            (Some(x), Some(y + 1)),
        ]
        .into_iter()
        .filter_map(|(x, y)| x.tuple_and(y))
        .collect()
    }
    fn dir8(self) -> Vec<(usize, usize)> {
        let (x, y) = self;
        let mut ret = self.dir4();
        ret.append(
            &mut iproduct!(
                [x.checked_sub(1), Some(x + 1)],
                [y.checked_sub(1), Some(y + 1)]
            )
            .filter_map(|(x, y)| x.tuple_and(y))
            .collect(),
        );
        ret
    }
}

#[cfg(test)]
mod test {
    use super::NextPos;
    use crate::traits::Sorted;

    #[test]
    fn next_pos_test() {
        assert_eq!(
            (1usize, 4usize).dir4().sorted(),
            [(0, 4), (1, 3), (1, 5), (2, 4)]
        );
        assert_eq!(
            (1usize, 4usize).dir8().sorted(),
            [
                (0, 3),
                (0, 4),
                (0, 5),
                (1, 3),
                (1, 5),
                (2, 3),
                (2, 4),
                (2, 5),
            ]
        );
    }
}

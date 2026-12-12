use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::ops::Range;

use crate::iter_macros::impl_double_ended_iter;
use crate::iter_macros::impl_exact_size_iterator;
use crate::iter_macros::impl_iter;
use crate::Ordinal;

/// Iterator over [`Ordinal`] values.
///
/// This iterator is created by [`Ordinal::all_values`](Ordinal::all_values).
///
/// # Example
///
/// ```
/// use ordinal_map::Ordinal;
///
/// assert_eq!(vec![false, true], bool::all_values().collect::<Vec<_>>());
/// ```
pub struct OrdinalValues<T> {
    iter: Range<usize>,
    _phantom: PhantomData<T>,
}

impl<T: Ordinal> OrdinalValues<T> {
    /// Create a new iterator.
    #[inline]
    pub(crate) fn new() -> Self {
        OrdinalValues {
            iter: 0..T::ORDINAL_SIZE,
            _phantom: PhantomData,
        }
    }

    #[inline]
    pub(crate) fn empty() -> Self {
        OrdinalValues {
            iter: 0..0,
            _phantom: PhantomData,
        }
    }

    #[inline]
    fn map(i: usize) -> T {
        T::from_ordinal(i).unwrap()
    }
}

impl<T: Ordinal> Iterator for OrdinalValues<T> {
    type Item = T;

    impl_iter!(map);
}

impl<T: Ordinal> ExactSizeIterator for OrdinalValues<T> {
    impl_exact_size_iterator!();
}

impl<T: Ordinal> DoubleEndedIterator for OrdinalValues<T> {
    impl_double_ended_iter!(map);
}

impl<T: Ordinal> FusedIterator for OrdinalValues<T> {}

impl<T> Clone for OrdinalValues<T> {
    #[inline]
    fn clone(&self) -> Self {
        OrdinalValues {
            iter: self.iter.clone(),
            _phantom: PhantomData,
        }
    }
}

impl<T: Ordinal + Debug> Debug for OrdinalValues<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut iter = self.clone();
        let Some(first) = iter.next() else {
            return write!(f, "[]");
        };
        if self.iter.end == T::ORDINAL_SIZE {
            write!(f, "[{:?}..]", first)
        } else {
            let Some(last) = iter.next_back() else {
                return write!(f, "[{:?}]", first);
            };
            write!(f, "[{:?}..={:?}]", first, last)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::iter::FusedIterator;

    use crate::Ordinal;

    #[test]
    fn test_iter_debug() {
        let mut iter = u8::all_values();
        assert_eq!("[0..]", format!("{:?}", iter));
        iter.next().unwrap();
        assert_eq!("[1..]", format!("{:?}", iter));
        iter.next_back().unwrap();
        assert_eq!("[1..=254]", format!("{:?}", iter));
        assert_eq!(254, iter.len());
        iter.nth(252).unwrap();
        assert_eq!("[254]", format!("{:?}", iter));
    }

    #[test]
    fn test_last() {
        let iter = u8::all_values();
        assert_eq!(Some(255), iter.last());
    }

    #[test]
    #[allow(clippy::iter_nth_zero)]
    fn test_nth_and_nth_back() {
        let mut iter = u8::all_values();
        assert_eq!(Some(0), iter.nth(0));
        assert_eq!(Some(10), iter.nth(9));
        assert_eq!(Some(255), iter.nth_back(0));
        assert_eq!(Some(245), iter.nth_back(9));
        assert_eq!(234, iter.len());
        assert_eq!(None, iter.nth(234));
        assert_eq!(0, iter.len());
        assert_eq!(None, iter.nth_back(0));

        if cfg!(target_pointer_width = "64") {
            let mut iter = u32::all_values();
            assert_eq!(Some(1_000_000_000), iter.nth(1_000_000_000));
            assert_eq!(Some(u32::MAX - 1_000_000_000), iter.nth_back(1_000_000_000));
        }
    }

    #[test]
    fn test_fold_and_rfold() {
        let mut iter = u8::all_values();
        assert_eq!(Some(0), iter.next());
        assert_eq!(Some(255), iter.next_back());
        let expected_fwd: Vec<u8> = (1..=254).collect();
        let expected_rev: Vec<u8> = (1..=254).rev().collect();
        assert_eq!(
            expected_fwd,
            iter.clone().fold(Vec::new(), |mut v, x| {
                v.push(x);
                v
            })
        );
        assert_eq!(
            expected_rev,
            iter.rfold(Vec::new(), |mut v, x| {
                v.push(x);
                v
            })
        );
    }

    #[test]
    fn test_fused() {
        fn assert_fused<I: FusedIterator>(_iter: &I) {}

        let mut iter = bool::all_values();
        assert_fused(&iter);
        assert_eq!(Some(false), iter.next());
        assert_eq!(Some(true), iter.next());
        assert_eq!(None, iter.next());
        assert_eq!(None, iter.next());
        assert_eq!(None, iter.next_back());
    }
}

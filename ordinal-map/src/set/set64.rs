use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::mem;
use std::slice;

use crate::iter_macros::impl_double_ended_iter;
use crate::iter_macros::impl_exact_size_iterator;
use crate::iter_macros::impl_iter;
use crate::set::set_ref::OrdinalSetRef;
use crate::Ordinal;

/// Iterator over [`OrdinalSet64`].
pub struct Iter64<T> {
    set: u64,
    _phantom: PhantomData<T>,
}

impl<T: Ordinal> Iterator for Iter64<T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let ordinal = self.set.trailing_zeros();
        if ordinal == u64::BITS {
            None
        } else {
            self.set &= !(1 << ordinal);
            Some(T::from_ordinal(ordinal as usize).unwrap())
        }
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();
        (len, Some(len))
    }

    #[inline]
    fn count(self) -> usize {
        self.len()
    }

    #[inline]
    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        if n >= self.len() {
            self.set = 0;
            return None;
        }
        for _ in 0..n {
            self.set &= self.set - 1;
        }
        self.next()
    }

    #[inline]
    fn fold<B, F>(self, mut init: B, mut f: F) -> B
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> B,
    {
        let mut set = self.set;
        while set != 0 {
            let ordinal = set.trailing_zeros();
            set &= !(1 << ordinal);
            init = f(init, T::from_ordinal(ordinal as usize).unwrap());
        }
        init
    }
}

impl<T: Ordinal> ExactSizeIterator for Iter64<T> {
    #[inline]
    fn len(&self) -> usize {
        self.set.count_ones() as usize
    }
}

impl<T: Ordinal> DoubleEndedIterator for Iter64<T> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let ordinal = (u64::BITS - 1).checked_sub(self.set.leading_zeros())?;
        self.set &= !(1 << ordinal);
        Some(T::from_ordinal(ordinal as usize).unwrap())
    }

    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        if n >= self.len() {
            self.set = 0;
            return None;
        }
        for _ in 0..n {
            let ordinal = (u64::BITS - 1) - self.set.leading_zeros();
            self.set &= !(1 << ordinal);
        }
        self.next_back()
    }

    #[inline]
    fn rfold<B, F>(self, mut init: B, mut f: F) -> B
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> B,
    {
        let mut set = self.set;
        while set != 0 {
            let ordinal = (u64::BITS - 1) - set.leading_zeros();
            set &= !(1 << ordinal);
            init = f(init, T::from_ordinal(ordinal as usize).unwrap());
        }
        init
    }
}

impl<T: Ordinal> FusedIterator for Iter64<T> {}

impl<T> Clone for Iter64<T> {
    #[inline]
    fn clone(&self) -> Self {
        Iter64 {
            set: self.set,
            _phantom: PhantomData,
        }
    }
}

impl<T: Ordinal + Debug> Debug for Iter64<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// Draining iterator over [`OrdinalSet64`].
pub struct Drain64<'a, T> {
    iter: Iter64<T>,
    _marker: PhantomData<&'a mut OrdinalSet64<T>>,
}

impl<T: Ordinal> Iterator for Drain64<'_, T> {
    type Item = T;

    impl_iter!();
}

impl<T: Ordinal> ExactSizeIterator for Drain64<'_, T> {
    impl_exact_size_iterator!();
}

impl<T: Ordinal> DoubleEndedIterator for Drain64<'_, T> {
    impl_double_ended_iter!();
}

impl<T: Ordinal> FusedIterator for Drain64<'_, T> {}

impl<T: Ordinal + Debug> Debug for Drain64<'_, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter.clone()).finish()
    }
}

/// Set for implementations of [`Ordinal`](crate::Ordinal) with a maximum ordinal size of 64.
///
/// This is implemented using a single `u64` value to store the set of elements.
/// To store set of arbitrary size, consider using [`OrdinalSet`](crate::set::OrdinalSet).
#[derive(Eq, PartialEq)]
pub struct OrdinalSet64<T> {
    set: u64,
    _phantom: PhantomData<T>,
}

impl<T: Ordinal> OrdinalSet64<T> {
    const ASSERT: () = {
        assert!(T::ORDINAL_SIZE <= u64::BITS as usize);
    };

    /// Create a new empty set.
    #[inline]
    pub const fn new() -> Self {
        const { Self::ASSERT };
        OrdinalSet64 {
            set: 0,
            _phantom: PhantomData,
        }
    }

    fn as_ref(&self) -> OrdinalSetRef<'_, T> {
        OrdinalSetRef::new(slice::from_ref(&self.set))
    }

    /// Create a set containing all possible elements of [`T`](Ordinal).
    #[inline]
    pub const fn all() -> Self {
        const { Self::ASSERT };
        OrdinalSet64 {
            set: match 1u64.checked_shl(T::ORDINAL_SIZE as u32) {
                Some(v) => v - 1,
                None => u64::MAX,
            },
            _phantom: PhantomData,
        }
    }

    /// Insert an element into the set, returning `true` if the element was not already present.
    #[inline]
    pub fn insert(&mut self, ordinal: T) -> bool {
        const { Self::ASSERT };
        let r = !self.contains(&ordinal);
        self.set |= 1 << ordinal.ordinal();
        r
    }

    /// Iterate over the elements of the set.
    #[inline]
    pub fn iter(&self) -> Iter64<T> {
        const { Self::ASSERT };
        Iter64 {
            set: self.set,
            _phantom: PhantomData,
        }
    }

    /// Clear the set, returning all elements as an iterator.
    #[inline]
    pub fn drain(&mut self) -> Drain64<'_, T> {
        const { Self::ASSERT };
        Drain64 {
            iter: Iter64 {
                set: mem::take(&mut self.set),
                _phantom: PhantomData,
            },
            _marker: PhantomData,
        }
    }

    /// Check if the set contains an element.
    #[inline]
    pub fn contains(&self, ordinal: &T) -> bool {
        const { Self::ASSERT };
        self.set & (1 << ordinal.ordinal()) != 0
    }
}

impl<T: Ordinal> Default for OrdinalSet64<T> {
    fn default() -> Self {
        OrdinalSet64::new()
    }
}

impl<T: Ordinal> Extend<T> for OrdinalSet64<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        const { OrdinalSet64::<T>::ASSERT };
        for ordinal in iter {
            self.set |= 1 << ordinal.ordinal();
        }
    }
}

impl<T: Ordinal> FromIterator<T> for OrdinalSet64<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut set = OrdinalSet64::new();
        set.extend(iter);
        set
    }
}

impl<T> Clone for OrdinalSet64<T> {
    fn clone(&self) -> Self {
        OrdinalSet64 {
            set: self.set,
            _phantom: PhantomData,
        }
    }
}

impl<T: Ordinal + Debug> Debug for OrdinalSet64<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.as_ref(), f)
    }
}

impl<T: Ordinal> IntoIterator for OrdinalSet64<T> {
    type Item = T;
    type IntoIter = Iter64<T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<T: Ordinal> IntoIterator for &OrdinalSet64<T> {
    type Item = T;
    type IntoIter = Iter64<T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;
    use std::iter::FusedIterator;

    use crate::set::OrdinalSet64;
    use crate::tests::util::test_exact_size_iterator;
    use crate::tests::util::Example4;

    // Fails at compilation time (as expected).
    // #[test]
    // fn test_more_than_64() {
    //     Set64::<u8>::new();
    // }

    #[test]
    fn test_all() {
        let set = OrdinalSet64::<Infallible>::all();
        assert_eq!(set.set, 0);
        assert_eq!(0, set.iter().len());

        let set = OrdinalSet64::<()>::all();
        assert_eq!(set.set, 0b1);
        assert_eq!(vec![()], set.iter().collect::<Vec<_>>());

        let set = OrdinalSet64::<Example4>::all();
        assert_eq!(set.set, 0b1111);
        assert_eq!(4, set.iter().len());

        // `[bool; 6]` has 2^6 == 64 elements.
        let set = OrdinalSet64::<[bool; 6]>::all();
        assert_eq!(set.set, u64::MAX);
        assert_eq!(64, set.iter().len());
    }

    #[quickcheck]
    fn qc_iterator(mut values: Vec<Example4>) -> bool {
        let set = OrdinalSet64::from_iter(values.iter().copied());
        values.sort();
        values.dedup();
        set.iter().collect::<Vec<_>>() == values
    }

    #[quickcheck]
    fn qc_double_ended_iterator(mut values: Vec<Example4>) -> bool {
        let set = OrdinalSet64::from_iter(values.iter().copied());
        values.sort();
        values.dedup();
        set.iter().rev().collect::<Vec<_>>() == values.into_iter().rev().collect::<Vec<_>>()
    }

    #[quickcheck]
    fn qc_exact_size_iterator(values: Vec<Example4>) {
        test_exact_size_iterator(OrdinalSet64::from_iter(values).iter());
    }

    #[test]
    #[allow(clippy::iter_nth_zero)]
    fn test_iter64_methods() {
        fn assert_fused<I: FusedIterator>(_iter: &I) {}

        let set = OrdinalSet64::from_iter([Example4::A, Example4::C, Example4::D]);
        assert_eq!(
            vec![Example4::A, Example4::C, Example4::D],
            (&set).into_iter().collect::<Vec<_>>()
        );
        assert_eq!(
            vec![Example4::A, Example4::C, Example4::D],
            set.clone().into_iter().collect::<Vec<_>>()
        );
        assert_fused(&set.iter());
        assert_eq!(3, set.iter().count());
        assert_eq!(Some(Example4::D), set.iter().last());
        assert_eq!(
            vec![Example4::A, Example4::C, Example4::D],
            set.iter().fold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );
        assert_eq!(
            vec![Example4::D, Example4::C, Example4::A],
            set.iter().rfold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );

        let mut it = set.iter();
        assert_eq!(Some(Example4::C), it.nth(1));
        assert_eq!(Some(Example4::D), it.nth_back(0));
        assert_eq!(None, it.next());
        assert_eq!(None, it.next_back());

        let mut it = set.iter();
        assert_eq!(Some(Example4::A), it.nth_back(2));
        assert_eq!(None, it.nth(0));

        let mut it = set.iter();
        assert_eq!(None, it.nth(3));
        assert_eq!(0, it.len());

        let mut it = set.iter();
        assert_eq!(None, it.nth_back(usize::MAX));
        assert_eq!(0, it.len());
    }

    #[test]
    fn test_drain64() {
        fn assert_fused<I: FusedIterator>(_iter: &I) {}

        let mut set = OrdinalSet64::from_iter([Example4::A, Example4::C, Example4::D]);
        {
            let mut drain = set.drain();
            assert_fused(&drain);
            assert_eq!(3, drain.len());
            assert_eq!("[A, C, D]", format!("{:?}", drain));
            assert_eq!(Some(Example4::A), drain.next());
            assert_eq!("[C, D]", format!("{:?}", drain));
            assert_eq!(Some(Example4::D), drain.next_back());
            assert_eq!(1, drain.len());
        }
        assert_eq!(0, set.iter().len());
        assert_eq!(None, set.drain().next());

        set.extend([Example4::B, Example4::D]);
        set.extend([Example4::A, Example4::B]);
        assert_eq!(
            vec![Example4::A, Example4::B, Example4::D],
            set.into_iter().collect::<Vec<_>>()
        );
    }
}

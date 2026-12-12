use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::iter::FusedIterator;

use crate::iter_macros::impl_double_ended_iter;
use crate::iter_macros::impl_iter;
use crate::set::array::OrdinalArraySet;
use crate::set::set::OrdinalSet;
use crate::set::set_mut::OrdinalSetMut;
use crate::set::set_ref::OrdinalSetRef;
use crate::Ordinal;
use crate::OrdinalValues;

trait SetContains<T> {
    fn contains(&self, value: &T) -> bool;
}

impl<T: Ordinal> SetContains<T> for OrdinalSetRef<'_, T> {
    #[inline]
    fn contains(&self, value: &T) -> bool {
        OrdinalSetRef::contains(self, value)
    }
}

impl<T: Ordinal> SetContains<T> for OrdinalSet<T> {
    #[inline]
    fn contains(&self, value: &T) -> bool {
        OrdinalSet::contains(self, value)
    }
}

impl<T: Ordinal, const S: usize> SetContains<T> for OrdinalArraySet<T, S> {
    #[inline]
    fn contains(&self, value: &T) -> bool {
        OrdinalArraySet::contains(self, value)
    }
}

struct SetIter<T, S> {
    iter: OrdinalValues<T>,
    set: S,
}

impl<T: Ordinal, S> SetIter<T, S> {
    #[inline]
    fn new(set: S) -> Self {
        SetIter {
            iter: T::all_values(),
            set,
        }
    }
}

impl<T: Ordinal, S: SetContains<T>> Iterator for SetIter<T, S> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let set = &self.set;
        self.iter.find(|v| set.contains(v))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.iter.len()))
    }

    #[inline]
    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }

    #[inline]
    fn fold<B, F>(self, init: B, mut f: F) -> B
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> B,
    {
        let set = self.set;
        self.iter.fold(
            init,
            |acc, v| {
                if set.contains(&v) {
                    f(acc, v)
                } else {
                    acc
                }
            },
        )
    }
}

impl<T: Ordinal, S: SetContains<T>> DoubleEndedIterator for SetIter<T, S> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        loop {
            let next = self.iter.next_back()?;
            if self.set.contains(&next) {
                return Some(next);
            }
        }
    }

    #[inline]
    fn rfold<B, F>(self, init: B, mut f: F) -> B
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> B,
    {
        let set = self.set;
        self.iter.rfold(
            init,
            |acc, v| {
                if set.contains(&v) {
                    f(acc, v)
                } else {
                    acc
                }
            },
        )
    }
}

impl<T: Ordinal, S: SetContains<T>> FusedIterator for SetIter<T, S> {}

impl<T, S: Clone> Clone for SetIter<T, S> {
    #[inline]
    fn clone(&self) -> Self {
        SetIter {
            iter: self.iter.clone(),
            set: self.set.clone(),
        }
    }
}

/// Iterator over elements of [`OrdinalSet`](crate::set::OrdinalSet)
/// or [`OrdinalArraySet`](crate::set::OrdinalArraySet).
pub struct Iter<'a, T> {
    iter: SetIter<T, OrdinalSetRef<'a, T>>,
}

impl<'a, T: Ordinal> Iter<'a, T> {
    #[inline]
    pub(crate) fn new(set: OrdinalSetRef<'a, T>) -> Self {
        Iter {
            iter: SetIter::new(set),
        }
    }
}

impl<'a, T: Ordinal> Iterator for Iter<'a, T> {
    type Item = T;

    impl_iter!();
}

impl<'a, T: Ordinal> DoubleEndedIterator for Iter<'a, T> {
    impl_double_ended_iter!();
}

impl<'a, T: Ordinal> FusedIterator for Iter<'a, T> {}

impl<'a, T> Clone for Iter<'a, T> {
    #[inline]
    fn clone(&self) -> Self {
        Iter {
            iter: self.iter.clone(),
        }
    }
}

impl<'a, T: Ordinal + Debug> Debug for Iter<'a, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// Owning iterator over elements of [`OrdinalSet`](crate::set::OrdinalSet).
pub struct IntoIter<T> {
    iter: SetIter<T, OrdinalSet<T>>,
}

impl<T: Ordinal> IntoIter<T> {
    #[inline]
    pub(crate) fn new(set: OrdinalSet<T>) -> Self {
        IntoIter {
            iter: SetIter::new(set),
        }
    }
}

impl<T: Ordinal> Iterator for IntoIter<T> {
    type Item = T;

    impl_iter!();
}

impl<T: Ordinal> DoubleEndedIterator for IntoIter<T> {
    impl_double_ended_iter!();
}

impl<T: Ordinal> FusedIterator for IntoIter<T> {}

impl<T> Clone for IntoIter<T> {
    #[inline]
    fn clone(&self) -> Self {
        IntoIter {
            iter: self.iter.clone(),
        }
    }
}

impl<T: Ordinal + Debug> Debug for IntoIter<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// Owning iterator over elements of [`OrdinalArraySet`](crate::set::OrdinalArraySet).
pub struct IntoIterArray<T, const S: usize> {
    iter: SetIter<T, OrdinalArraySet<T, S>>,
}

impl<T: Ordinal, const S: usize> IntoIterArray<T, S> {
    #[inline]
    pub(crate) fn new(set: OrdinalArraySet<T, S>) -> Self {
        IntoIterArray {
            iter: SetIter::new(set),
        }
    }
}

impl<T: Ordinal, const S: usize> Iterator for IntoIterArray<T, S> {
    type Item = T;

    impl_iter!();
}

impl<T: Ordinal, const S: usize> DoubleEndedIterator for IntoIterArray<T, S> {
    impl_double_ended_iter!();
}

impl<T: Ordinal, const S: usize> FusedIterator for IntoIterArray<T, S> {}

impl<T, const S: usize> Clone for IntoIterArray<T, S> {
    #[inline]
    fn clone(&self) -> Self {
        IntoIterArray {
            iter: self.iter.clone(),
        }
    }
}

impl<T: Ordinal + Debug, const S: usize> Debug for IntoIterArray<T, S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// Draining iterator over elements of [`OrdinalSet`](crate::set::OrdinalSet)
/// or [`OrdinalArraySet`](crate::set::OrdinalArraySet).
pub struct Drain<'a, T> {
    iter: OrdinalValues<T>,
    set: OrdinalSetMut<'a, T>,
}

impl<'a, T: Ordinal> Drain<'a, T> {
    #[inline]
    pub(crate) fn new(set: OrdinalSetMut<'a, T>) -> Self {
        let iter = if set.is_empty_words() {
            OrdinalValues::empty()
        } else {
            T::all_values()
        };
        Drain { iter, set }
    }
}

impl<T> Drop for Drain<'_, T> {
    #[inline]
    fn drop(&mut self) {
        self.set.clear();
    }
}

impl<T: Ordinal> Iterator for Drain<'_, T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let set = &mut self.set;
        self.iter.find(|v| set.remove(v))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.iter.len()))
    }

    #[inline]
    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }
}

impl<T: Ordinal> DoubleEndedIterator for Drain<'_, T> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some(next) = self.iter.next_back() {
            if self.set.remove(&next) {
                return Some(next);
            }
        }
        None
    }
}

impl<T: Ordinal> FusedIterator for Drain<'_, T> {}

impl<T: Ordinal + Debug> Debug for Drain<'_, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(Iter {
                iter: SetIter {
                    iter: self.iter.clone(),
                    set: self.set.as_ref(),
                },
            })
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;
    use std::iter::FusedIterator;

    use crate::set::ordinal_array_set_s;
    use crate::set::OrdinalArraySet;
    use crate::set::OrdinalSet;
    use crate::tests::util::Example4;

    fn assert_fused<I: FusedIterator>(_iter: &I) {}

    fn test_set_iter<I>(iter: I)
    where
        I: DoubleEndedIterator<Item = u8> + FusedIterator + Clone + Debug,
    {
        assert_fused(&iter);
        assert_eq!("[3, 70, 200]", format!("{:?}", iter));
        assert_eq!(vec![3, 70, 200], iter.clone().collect::<Vec<_>>());
        assert_eq!(3, iter.clone().count());
        assert_eq!(Some(200), iter.clone().last());
        assert_eq!(
            vec![3, 70, 200],
            iter.clone().fold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );
        assert_eq!(
            vec![200, 70, 3],
            iter.clone().rfold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );

        let mut it = iter;
        assert_eq!(Some(3), it.next());
        assert_eq!(Some(200), it.next_back());
        assert_eq!(
            vec![70],
            it.clone().fold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );
        assert_eq!(Some(70), it.next());
        assert_eq!(None, it.next());
        assert_eq!(None, it.next_back());
    }

    #[test]
    fn test_set_iter_methods() {
        let mut set: OrdinalSet<u8> = OrdinalSet::new();
        set.insert(3);
        set.insert(70);
        set.insert(200);

        test_set_iter(set.iter());
        test_set_iter((&set).into_iter());
        test_set_iter(set.into_iter());

        let mut array_set: OrdinalArraySet<u8, { ordinal_array_set_s::<u8>() }> =
            OrdinalArraySet::new();
        array_set.insert(3);
        array_set.insert(70);
        array_set.insert(200);

        test_set_iter(array_set.iter());
        test_set_iter((&array_set).into_iter());
        test_set_iter(array_set.into_iter());
    }

    #[test]
    fn test_set_drain() {
        // Empty large set (no allocation).
        let mut empty_large: OrdinalSet<u16> = OrdinalSet::new();
        assert_eq!(None, empty_large.drain().next());

        // Large OrdinalSet (partial drain + drop clears remaining).
        let mut set: OrdinalSet<u8> = OrdinalSet::new();
        set.insert(3);
        set.insert(70);
        set.insert(200);
        {
            let mut drain = set.drain();
            assert_fused(&drain);
            assert_eq!("[3, 70, 200]", format!("{:?}", drain));
            assert_eq!(Some(3), drain.next());
            assert_eq!(Some(200), drain.next_back());
            assert_eq!("[70]", format!("{:?}", drain));
        }
        assert_eq!(Vec::<u8>::new(), set.iter().collect::<Vec<_>>());
        set.extend([5, 10]);
        set.extend([10, 200]);
        assert_eq!(vec![5, 10, 200], set.iter().collect::<Vec<_>>());

        // Small OrdinalSet (inline u64).
        let mut small: OrdinalSet<Example4> = OrdinalSet::new();
        small.insert(Example4::B);
        small.insert(Example4::D);
        assert_eq!(Some(Example4::D), small.drain().last());
        assert_eq!(0, small.iter().count());

        // OrdinalArraySet.
        let mut array_set: OrdinalArraySet<u8, { ordinal_array_set_s::<u8>() }> =
            OrdinalArraySet::new();
        array_set.insert(3);
        array_set.insert(70);
        array_set.insert(200);
        {
            let mut drain = array_set.drain();
            assert_fused(&drain);
            assert_eq!("[3, 70, 200]", format!("{:?}", drain));
            assert_eq!(Some(3), drain.next());
            assert_eq!(Some(200), drain.last());
        }
        assert_eq!(Vec::<u8>::new(), array_set.iter().collect::<Vec<_>>());
        array_set.extend([5, 10]);
        array_set.extend([10, 200]);
        assert_eq!(vec![5, 10, 200], array_set.iter().collect::<Vec<_>>());
    }
}

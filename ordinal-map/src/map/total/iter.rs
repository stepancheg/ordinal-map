use std::array;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::iter::FusedIterator;
use std::slice;
use std::vec;

use crate::iter_macros::impl_double_ended_iter;
use crate::iter_macros::impl_exact_size_iterator;
use crate::iter_macros::impl_iter;
use crate::map::enumerate::OrdinalEnumerate;
use crate::Ordinal;

/// Iterator created from
/// [`OrdinalTotalMap`](crate::map::total::OrdinalTotalMap) and
/// [`OrdinalTotalArrayMap`](crate::map::total::OrdinalTotalArrayMap).
pub struct Iter<'a, K, V> {
    iter: OrdinalEnumerate<K, slice::Iter<'a, V>>,
}

impl<'a, K, V> Iter<'a, K, V> {
    pub(crate) fn new(iter: slice::Iter<'a, V>, next: usize) -> Self {
        Iter {
            iter: OrdinalEnumerate::new(iter, next),
        }
    }
}

impl<'a, K: Ordinal, V> Iterator for Iter<'a, K, V> {
    type Item = (K, &'a V);

    impl_iter!();
}

impl<'a, K: Ordinal, V> ExactSizeIterator for Iter<'a, K, V> {
    impl_exact_size_iterator!();
}

impl<'a, K: Ordinal, V> DoubleEndedIterator for Iter<'a, K, V> {
    impl_double_ended_iter!();
}

impl<'a, K: Ordinal, V> FusedIterator for Iter<'a, K, V> {}

impl<'a, K, V> Clone for Iter<'a, K, V> {
    fn clone(&self) -> Self {
        Iter {
            iter: self.iter.clone(),
        }
    }
}

impl<'a, K: Ordinal + Debug, V: Debug> Debug for Iter<'a, K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// Mutable iterator created from
/// [`OrdinalTotalMap`](crate::map::total::OrdinalTotalMap) and
/// [`OrdinalTotalArrayMap`](crate::map::total::OrdinalTotalArrayMap).
pub struct IterMut<'a, K, V> {
    iter: OrdinalEnumerate<K, slice::IterMut<'a, V>>,
}

impl<'a, K: Ordinal, V> IterMut<'a, K, V> {
    #[inline]
    pub(crate) fn new(iter: slice::IterMut<'a, V>) -> Self {
        IterMut {
            iter: OrdinalEnumerate::new(iter, 0),
        }
    }

    pub(crate) fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.iter.iter.as_slice().iter(), self.iter.next)
    }
}

impl<'a, K: Ordinal, V> Iterator for IterMut<'a, K, V> {
    type Item = (K, &'a mut V);

    impl_iter!();
}

impl<'a, K: Ordinal, V> ExactSizeIterator for IterMut<'a, K, V> {
    impl_exact_size_iterator!();
}

impl<'a, K: Ordinal, V> DoubleEndedIterator for IterMut<'a, K, V> {
    impl_double_ended_iter!();
}

impl<'a, K: Ordinal, V> FusedIterator for IterMut<'a, K, V> {}

impl<'a, K: Ordinal + Debug, V: Debug> Debug for IterMut<'a, K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// Iterator created from [`TotalArrayMap`](crate::map::total::OrdinalTotalArrayMap).
pub struct IntoIterArray<K, V, const S: usize> {
    iter: OrdinalEnumerate<K, array::IntoIter<V, S>>,
}

impl<K, V, const S: usize> IntoIterArray<K, V, S> {
    #[inline]
    pub(crate) fn new(iter: array::IntoIter<V, S>) -> Self {
        IntoIterArray {
            iter: OrdinalEnumerate::new(iter, 0),
        }
    }

    pub(crate) fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.iter.iter.as_slice().iter(), self.iter.next)
    }
}

impl<K: Ordinal, V, const S: usize> Iterator for IntoIterArray<K, V, S> {
    type Item = (K, V);

    impl_iter!();
}

impl<K: Ordinal, V, const S: usize> ExactSizeIterator for IntoIterArray<K, V, S> {
    impl_exact_size_iterator!();
}

impl<K: Ordinal, V, const S: usize> DoubleEndedIterator for IntoIterArray<K, V, S> {
    impl_double_ended_iter!();
}

impl<K: Ordinal, V, const S: usize> FusedIterator for IntoIterArray<K, V, S> {}

impl<K, V: Clone, const S: usize> Clone for IntoIterArray<K, V, S> {
    fn clone(&self) -> Self {
        IntoIterArray {
            iter: self.iter.clone(),
        }
    }
}

impl<K: Ordinal + Debug, V: Debug, const S: usize> Debug for IntoIterArray<K, V, S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// Iterator created from [`OrdinalTotalMap`](crate::map::total::OrdinalTotalMap).
pub struct IntoIter<K, V> {
    iter: OrdinalEnumerate<K, vec::IntoIter<V>>,
}

impl<K, V> IntoIter<K, V> {
    #[inline]
    pub(crate) fn new(iter: vec::IntoIter<V>) -> Self {
        IntoIter {
            iter: OrdinalEnumerate::new(iter, 0),
        }
    }

    pub(crate) fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.iter.iter.as_slice().iter(), self.iter.next)
    }
}

impl<K: Ordinal, V> Iterator for IntoIter<K, V> {
    type Item = (K, V);

    impl_iter!();
}

impl<K: Ordinal, V> ExactSizeIterator for IntoIter<K, V> {
    impl_exact_size_iterator!();
}

impl<K: Ordinal, V> DoubleEndedIterator for IntoIter<K, V> {
    impl_double_ended_iter!();
}

impl<K: Ordinal, V> FusedIterator for IntoIter<K, V> {}

impl<K: Ordinal + Debug, V: Debug> Debug for IntoIter<K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<K, V: Clone> Clone for IntoIter<K, V> {
    fn clone(&self) -> Self {
        IntoIter {
            iter: self.iter.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::iter::FusedIterator;

    use crate::map::total::OrdinalTotalArrayMap;
    use crate::map::total::OrdinalTotalMap;
    use crate::tests::util::Example4;
    use crate::Ordinal;

    fn assert_fused<I: FusedIterator>(_iter: &I) {}

    fn test_total_iter<I>(mut iter: I, expected: Vec<(Example4, usize)>)
    where
        I: ExactSizeIterator<Item = (Example4, usize)> + DoubleEndedIterator + FusedIterator,
    {
        assert_fused(&iter);
        assert_eq!((expected.len(), Some(expected.len())), iter.size_hint());
        assert_eq!(expected.len(), iter.len());
        assert_eq!(expected.first().copied(), iter.next());
        assert_eq!(expected.last().copied(), iter.next_back());
        assert_eq!(expected.len().saturating_sub(2), iter.len());
        assert_eq!(expected.get(2).copied(), iter.nth(1));
        assert_eq!(None, iter.nth(10));
        assert_eq!(0, iter.len());
        assert_eq!(None, iter.next());
        assert_eq!(None, iter.next_back());
    }

    #[test]
    #[allow(clippy::iter_nth_zero)]
    fn test_total_map_iters() {
        let mut map = OrdinalTotalMap::new(|k: Example4| k.ordinal() * 10);
        let expected: Vec<_> = Example4::all_values()
            .map(|k| (k, k.ordinal() * 10))
            .collect();

        test_total_iter(map.iter().map(|(k, &v)| (k, v)), expected.clone());
        assert_eq!(expected.len(), map.iter().count());
        assert_eq!(
            expected.last().copied(),
            map.iter().last().map(|(k, &v)| (k, v))
        );
        assert_eq!(
            expected,
            map.iter().fold(Vec::new(), |mut acc, (k, &v)| {
                acc.push((k, v));
                acc
            })
        );
        assert_eq!(
            expected.iter().copied().rev().collect::<Vec<_>>(),
            map.iter().rfold(Vec::new(), |mut acc, (k, &v)| {
                acc.push((k, v));
                acc
            })
        );
        {
            let mut it = map.iter();
            assert_eq!(Some((Example4::C, &20)), it.nth(2));
            assert_eq!(Some((Example4::D, &30)), it.nth_back(0));
            assert_eq!(None, it.nth_back(0));
        }

        // IterMut
        assert_fused(&map.iter_mut());
        assert_eq!(expected.len(), map.iter_mut().count());
        assert_eq!(Some((Example4::D, &mut 30)), map.iter_mut().last());
        for (_, v) in &mut map {
            *v += 1;
        }
        for (_, v) in &mut map {
            *v -= 1;
        }
        assert_eq!(
            expected,
            map.iter_mut().fold(Vec::new(), |mut acc, (k, v)| {
                acc.push((k, *v));
                acc
            })
        );
        assert_eq!(
            expected.iter().copied().rev().collect::<Vec<_>>(),
            map.iter_mut().rfold(Vec::new(), |mut acc, (k, v)| {
                acc.push((k, *v));
                acc
            })
        );
        {
            let mut it = map.iter_mut();
            assert_eq!(Some((Example4::B, &mut 10)), it.nth(1));
            assert_eq!(Some((Example4::C, &mut 20)), it.nth_back(1));
            assert_eq!(None, it.nth(0));
        }

        // IntoIter
        test_total_iter(map.clone().into_iter(), expected.clone());
        assert_eq!(expected.len(), map.clone().into_iter().count());
        assert_eq!(expected.last().copied(), map.clone().into_iter().last());
        assert_eq!(
            expected,
            map.clone().into_iter().fold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );
        assert_eq!(
            expected.iter().copied().rev().collect::<Vec<_>>(),
            map.into_iter().rfold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );
    }

    #[test]
    fn test_total_array_map_into_iter() {
        let mut map: OrdinalTotalArrayMap<Example4, usize, { Example4::ORDINAL_SIZE }> =
            OrdinalTotalArrayMap::new(|k: Example4| k.ordinal() * 10);
        for (_, v) in &mut map {
            *v += 1;
        }
        for (_, v) in &mut map {
            *v -= 1;
        }
        let expected: Vec<_> = Example4::all_values()
            .map(|k| (k, k.ordinal() * 10))
            .collect();

        test_total_iter(map.clone().into_iter(), expected.clone());
        assert_eq!(expected.len(), map.clone().into_iter().count());
        assert_eq!(expected.last().copied(), map.clone().into_iter().last());
        assert_eq!(
            expected,
            map.clone().into_iter().fold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );
        assert_eq!(
            expected.iter().copied().rev().collect::<Vec<_>>(),
            map.into_iter().rfold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );
    }
}

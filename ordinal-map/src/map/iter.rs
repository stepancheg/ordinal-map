use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::iter::FusedIterator;
use std::mem;

use crate::iter_macros::impl_double_ended_iter;
use crate::iter_macros::impl_iter;
use crate::map::total;
use crate::Ordinal;

/// Iterator over the entries of
/// [`OrdinalMap`](crate::map::OrdinalMap) and [`OrdinalArrayMap`](crate::map::OrdinalArrayMap).
pub struct Iter<'a, K, V> {
    iter: total::Iter<'a, K, Option<V>>,
}

impl<'a, K, V> Iter<'a, K, V> {
    #[inline]
    pub(crate) fn new(iter: total::Iter<'a, K, Option<V>>) -> Self {
        Iter { iter }
    }

    #[inline]
    fn filter_map((k, v): (K, &'a Option<V>)) -> Option<(K, &'a V)> {
        Some((k, v.as_ref()?))
    }
}

impl<'a, K: Ordinal, V> Iterator for Iter<'a, K, V> {
    type Item = (K, &'a V);

    impl_iter!(filter_map);
}

impl<'a, K: Ordinal, V> DoubleEndedIterator for Iter<'a, K, V> {
    impl_double_ended_iter!(filter_map);
}

impl<'a, K: Ordinal, V> FusedIterator for Iter<'a, K, V> {}

impl<'a, K, V> Clone for Iter<'a, K, V> {
    #[inline]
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

/// Iterator over mutable references to the entries of
/// [`OrdinalMap`](crate::map::OrdinalMap) and [`OrdinalArrayMap`](crate::map::OrdinalArrayMap).
pub struct IterMut<'a, K, V> {
    iter: total::IterMut<'a, K, Option<V>>,
}

impl<'a, K: Ordinal, V> IterMut<'a, K, V> {
    #[inline]
    pub(crate) fn new(iter: total::IterMut<'a, K, Option<V>>) -> Self {
        IterMut { iter }
    }

    fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.iter.iter())
    }

    #[inline]
    fn filter_map((k, v): (K, &'a mut Option<V>)) -> Option<(K, &'a mut V)> {
        Some((k, v.as_mut()?))
    }
}

impl<'a, K: Ordinal, V> Iterator for IterMut<'a, K, V> {
    type Item = (K, &'a mut V);

    impl_iter!(filter_map);
}

impl<'a, K: Ordinal, V> DoubleEndedIterator for IterMut<'a, K, V> {
    impl_double_ended_iter!(filter_map);
}

impl<'a, K: Ordinal, V> FusedIterator for IterMut<'a, K, V> {}

impl<'a, K: Ordinal + Debug, V: Debug> Debug for IterMut<'a, K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// Iterator over the keys of [`OrdinalMap`](crate::map::OrdinalMap)
/// and [`OrdinalArrayMap`](crate::map::OrdinalArrayMap).
pub struct Keys<'a, K, V> {
    iter: Iter<'a, K, V>,
}

impl<'a, K: Ordinal, V> Keys<'a, K, V> {
    #[inline]
    pub(crate) fn new(iter: Iter<'a, K, V>) -> Self {
        Keys { iter }
    }

    #[inline]
    fn map((k, _): (K, &'a V)) -> K {
        k
    }
}

impl<'a, K: Ordinal, V> Iterator for Keys<'a, K, V> {
    type Item = K;

    impl_iter!(map);
}

impl<'a, K: Ordinal, V> DoubleEndedIterator for Keys<'a, K, V> {
    impl_double_ended_iter!(map);
}

impl<'a, K: Ordinal, V> FusedIterator for Keys<'a, K, V> {}

impl<'a, K, V> Clone for Keys<'a, K, V> {
    #[inline]
    fn clone(&self) -> Self {
        Keys {
            iter: self.iter.clone(),
        }
    }
}

impl<'a, K: Ordinal + Debug, V> Debug for Keys<'a, K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// Iterator over the values of [`OrdinalMap`](crate::map::OrdinalMap)
/// and [`OrdinalArrayMap`](crate::map::OrdinalArrayMap).
pub struct Values<'a, K, V> {
    iter: Iter<'a, K, V>,
}

impl<'a, K: Ordinal, V> Values<'a, K, V> {
    #[inline]
    pub(crate) fn new(iter: Iter<'a, K, V>) -> Self {
        Values { iter }
    }

    #[inline]
    fn map((_, v): (K, &'a V)) -> &'a V {
        v
    }
}

impl<'a, K: Ordinal, V> Iterator for Values<'a, K, V> {
    type Item = &'a V;

    impl_iter!(map);
}

impl<'a, K: Ordinal, V> DoubleEndedIterator for Values<'a, K, V> {
    impl_double_ended_iter!(map);
}

impl<'a, K: Ordinal, V> FusedIterator for Values<'a, K, V> {}

impl<'a, K, V> Clone for Values<'a, K, V> {
    #[inline]
    fn clone(&self) -> Self {
        Values {
            iter: self.iter.clone(),
        }
    }
}

impl<'a, K: Ordinal, V: Debug> Debug for Values<'a, K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// Iterator over mutable references to the values of
/// [`OrdinalMap`](crate::map::OrdinalMap) and [`OrdinalArrayMap`](crate::map::OrdinalArrayMap).
pub struct ValuesMut<'a, K, V> {
    iter: IterMut<'a, K, V>,
}

impl<'a, K: Ordinal, V> ValuesMut<'a, K, V> {
    #[inline]
    pub(crate) fn new(iter: IterMut<'a, K, V>) -> Self {
        ValuesMut { iter }
    }

    fn iter(&self) -> Values<'_, K, V> {
        Values {
            iter: self.iter.iter(),
        }
    }

    #[inline]
    fn map((_, v): (K, &'a mut V)) -> &'a mut V {
        v
    }
}

impl<'a, K: Ordinal, V> Iterator for ValuesMut<'a, K, V> {
    type Item = &'a mut V;

    impl_iter!(map);
}

impl<'a, K: Ordinal, V> DoubleEndedIterator for ValuesMut<'a, K, V> {
    impl_double_ended_iter!(map);
}

impl<'a, K: Ordinal, V> FusedIterator for ValuesMut<'a, K, V> {}

impl<'a, K: Ordinal, V: Debug> Debug for ValuesMut<'a, K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// Iterator that removes all key-value pairs from [`OrdinalMap`](crate::map::OrdinalMap)
/// or [`OrdinalArrayMap`](crate::map::OrdinalArrayMap).
pub struct Drain<'a, K: Ordinal, V> {
    iter: total::IterMut<'a, K, Option<V>>,
}

impl<'a, K: Ordinal, V> Drain<'a, K, V> {
    pub(crate) fn new(iter: total::IterMut<'a, K, Option<V>>) -> Self {
        Drain { iter }
    }

    fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.iter.iter())
    }
}

impl<'a, K: Ordinal, V> Drop for Drain<'a, K, V> {
    fn drop(&mut self) {
        for _ in self {}
    }
}

impl<'a, K: Ordinal, V> Iterator for Drain<'a, K, V> {
    type Item = (K, V);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.find_map(|(k, v)| mem::take(v).map(|v| (k, v)))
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

impl<'a, K: Ordinal, V> DoubleEndedIterator for Drain<'a, K, V> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some((k, v)) = self.iter.next_back() {
            if let Some(v) = mem::take(v) {
                return Some((k, v));
            }
        }
        None
    }
}

impl<'a, K: Ordinal, V> FusedIterator for Drain<'a, K, V> {}

impl<'a, K: Ordinal + Debug, V: Debug> Debug for Drain<'a, K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// Iterator created from [`OrdinalArrayMap`](crate::map::OrdinalArrayMap).
pub struct IntoIterArray<K, V, const S: usize> {
    iter: total::IntoIterArray<K, Option<V>, S>,
}

impl<K: Ordinal, V, const S: usize> IntoIterArray<K, V, S> {
    #[inline]
    pub(crate) fn new(iter: total::IntoIterArray<K, Option<V>, S>) -> Self {
        IntoIterArray { iter }
    }

    fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.iter.iter())
    }

    #[inline]
    fn filter_map((k, v): (K, Option<V>)) -> Option<(K, V)> {
        Some((k, v?))
    }
}

impl<K: Ordinal, V, const S: usize> Iterator for IntoIterArray<K, V, S> {
    type Item = (K, V);

    impl_iter!(filter_map);
}

impl<K: Ordinal, V, const S: usize> DoubleEndedIterator for IntoIterArray<K, V, S> {
    impl_double_ended_iter!(filter_map);
}

impl<K: Ordinal, V, const S: usize> FusedIterator for IntoIterArray<K, V, S> {}

impl<K: Ordinal + Debug, V: Debug, const S: usize> Debug for IntoIterArray<K, V, S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<K, V: Clone, const S: usize> Clone for IntoIterArray<K, V, S> {
    fn clone(&self) -> Self {
        IntoIterArray {
            iter: self.iter.clone(),
        }
    }
}

/// Iterator created from [`OrdinalMap`](crate::map::OrdinalMap).
pub struct IntoIter<K, V> {
    iter: total::IntoIter<K, Option<V>>,
}

impl<K, V> IntoIter<K, V> {
    pub(crate) fn new(iter: total::IntoIter<K, Option<V>>) -> Self {
        IntoIter { iter }
    }

    fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.iter.iter())
    }

    #[inline]
    fn filter_map((k, v): (K, Option<V>)) -> Option<(K, V)> {
        Some((k, v?))
    }
}

impl<K: Ordinal, V> Iterator for IntoIter<K, V> {
    type Item = (K, V);

    impl_iter!(filter_map);
}

impl<K: Ordinal, V> DoubleEndedIterator for IntoIter<K, V> {
    impl_double_ended_iter!(filter_map);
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

/// Owning iterator over the keys of [`OrdinalMap`](crate::map::OrdinalMap).
pub struct IntoKeys<K, V> {
    iter: IntoIter<K, V>,
}

impl<K: Ordinal, V> IntoKeys<K, V> {
    #[inline]
    pub(crate) fn new(iter: IntoIter<K, V>) -> Self {
        IntoKeys { iter }
    }

    fn iter(&self) -> Keys<'_, K, V> {
        Keys::new(self.iter.iter())
    }

    #[inline]
    fn map((k, _): (K, V)) -> K {
        k
    }
}

impl<K: Ordinal, V> Iterator for IntoKeys<K, V> {
    type Item = K;

    impl_iter!(map);
}

impl<K: Ordinal, V> DoubleEndedIterator for IntoKeys<K, V> {
    impl_double_ended_iter!(map);
}

impl<K: Ordinal, V> FusedIterator for IntoKeys<K, V> {}

impl<K: Ordinal + Debug, V> Debug for IntoKeys<K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<K, V: Clone> Clone for IntoKeys<K, V> {
    #[inline]
    fn clone(&self) -> Self {
        IntoKeys {
            iter: self.iter.clone(),
        }
    }
}

/// Owning iterator over the values of [`OrdinalMap`](crate::map::OrdinalMap).
pub struct IntoValues<K, V> {
    iter: IntoIter<K, V>,
}

impl<K: Ordinal, V> IntoValues<K, V> {
    #[inline]
    pub(crate) fn new(iter: IntoIter<K, V>) -> Self {
        IntoValues { iter }
    }

    fn iter(&self) -> Values<'_, K, V> {
        Values::new(self.iter.iter())
    }

    #[inline]
    fn map((_, v): (K, V)) -> V {
        v
    }
}

impl<K: Ordinal, V> Iterator for IntoValues<K, V> {
    type Item = V;

    impl_iter!(map);
}

impl<K: Ordinal, V> DoubleEndedIterator for IntoValues<K, V> {
    impl_double_ended_iter!(map);
}

impl<K: Ordinal, V> FusedIterator for IntoValues<K, V> {}

impl<K: Ordinal, V: Debug> Debug for IntoValues<K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<K, V: Clone> Clone for IntoValues<K, V> {
    #[inline]
    fn clone(&self) -> Self {
        IntoValues {
            iter: self.iter.clone(),
        }
    }
}

/// Owning iterator over the keys of [`OrdinalArrayMap`](crate::map::OrdinalArrayMap).
pub struct IntoKeysArray<K, V, const S: usize> {
    iter: IntoIterArray<K, V, S>,
}

impl<K: Ordinal, V, const S: usize> IntoKeysArray<K, V, S> {
    #[inline]
    pub(crate) fn new(iter: IntoIterArray<K, V, S>) -> Self {
        IntoKeysArray { iter }
    }

    fn iter(&self) -> Keys<'_, K, V> {
        Keys::new(self.iter.iter())
    }

    #[inline]
    fn map((k, _): (K, V)) -> K {
        k
    }
}

impl<K: Ordinal, V, const S: usize> Iterator for IntoKeysArray<K, V, S> {
    type Item = K;

    impl_iter!(map);
}

impl<K: Ordinal, V, const S: usize> DoubleEndedIterator for IntoKeysArray<K, V, S> {
    impl_double_ended_iter!(map);
}

impl<K: Ordinal, V, const S: usize> FusedIterator for IntoKeysArray<K, V, S> {}

impl<K: Ordinal + Debug, V, const S: usize> Debug for IntoKeysArray<K, V, S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<K, V: Clone, const S: usize> Clone for IntoKeysArray<K, V, S> {
    #[inline]
    fn clone(&self) -> Self {
        IntoKeysArray {
            iter: self.iter.clone(),
        }
    }
}

/// Owning iterator over the values of [`OrdinalArrayMap`](crate::map::OrdinalArrayMap).
pub struct IntoValuesArray<K, V, const S: usize> {
    iter: IntoIterArray<K, V, S>,
}

impl<K: Ordinal, V, const S: usize> IntoValuesArray<K, V, S> {
    #[inline]
    pub(crate) fn new(iter: IntoIterArray<K, V, S>) -> Self {
        IntoValuesArray { iter }
    }

    fn iter(&self) -> Values<'_, K, V> {
        Values::new(self.iter.iter())
    }

    #[inline]
    fn map((_, v): (K, V)) -> V {
        v
    }
}

impl<K: Ordinal, V, const S: usize> Iterator for IntoValuesArray<K, V, S> {
    type Item = V;

    impl_iter!(map);
}

impl<K: Ordinal, V, const S: usize> DoubleEndedIterator for IntoValuesArray<K, V, S> {
    impl_double_ended_iter!(map);
}

impl<K: Ordinal, V, const S: usize> FusedIterator for IntoValuesArray<K, V, S> {}

impl<K: Ordinal, V: Debug, const S: usize> Debug for IntoValuesArray<K, V, S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<K, V: Clone, const S: usize> Clone for IntoValuesArray<K, V, S> {
    #[inline]
    fn clone(&self) -> Self {
        IntoValuesArray {
            iter: self.iter.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::iter::FusedIterator;

    use crate::map::OrdinalArrayMap;
    use crate::map::OrdinalMap;
    use crate::tests::util::Example4;
    use crate::Ordinal;

    fn assert_fused<I: FusedIterator>(_iter: &I) {}

    #[test]
    fn test_map_iters() {
        let mut map = OrdinalMap::new();
        map.insert(Example4::B, 10);
        map.insert(Example4::D, 30);

        let expected = vec![(Example4::B, 10), (Example4::D, 30)];
        let expected_rev = vec![(Example4::D, 30), (Example4::B, 10)];

        // Iter
        assert_fused(&map.iter());
        assert_eq!((0, Some(4)), map.iter().size_hint());
        assert_eq!(Some((Example4::D, &30)), map.iter().last());
        assert_eq!(
            expected,
            map.iter().fold(Vec::new(), |mut acc, (k, &v)| {
                acc.push((k, v));
                acc
            })
        );
        assert_eq!(
            expected_rev,
            map.iter().rfold(Vec::new(), |mut acc, (k, &v)| {
                acc.push((k, v));
                acc
            })
        );

        // Keys
        assert_fused(&map.keys());
        assert_eq!("[B, D]", format!("{:?}", map.keys()));
        assert_eq!(2, map.keys().count());
        assert_eq!(Some(Example4::D), map.keys().last());
        assert_eq!(Some(Example4::D), map.keys().nth(1));
        assert_eq!(Some(Example4::B), map.keys().nth_back(1));
        assert_eq!(
            vec![Example4::B, Example4::D],
            map.keys().fold(Vec::new(), |mut acc, k| {
                acc.push(k);
                acc
            })
        );
        assert_eq!(
            vec![Example4::D, Example4::B],
            map.keys().rfold(Vec::new(), |mut acc, k| {
                acc.push(k);
                acc
            })
        );

        // Values
        assert_fused(&map.values());
        assert_eq!(2, map.values().count());
        assert_eq!(Some(&30), map.values().last());
        assert_eq!(
            vec![10, 30],
            map.values().fold(Vec::new(), |mut acc, &v| {
                acc.push(v);
                acc
            })
        );
        assert_eq!(
            vec![30, 10],
            map.values().rfold(Vec::new(), |mut acc, &v| {
                acc.push(v);
                acc
            })
        );

        // IterMut
        assert_fused(&map.iter_mut());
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
            expected_rev,
            map.iter_mut().rfold(Vec::new(), |mut acc, (k, v)| {
                acc.push((k, *v));
                acc
            })
        );

        // ValuesMut
        assert_fused(&map.values_mut());
        assert_eq!(Some(&mut 30), map.values_mut().last());
        assert_eq!(
            vec![10, 30],
            map.values_mut().fold(Vec::new(), |mut acc, v| {
                acc.push(*v);
                acc
            })
        );
        assert_eq!(
            vec![30, 10],
            map.values_mut().rfold(Vec::new(), |mut acc, v| {
                acc.push(*v);
                acc
            })
        );

        // IntoIter
        assert_fused(&map.clone().into_iter());
        assert_eq!(Some((Example4::D, 30)), map.clone().into_iter().last());
        assert_eq!(
            expected,
            map.clone().into_iter().fold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );
        assert_eq!(
            expected_rev,
            map.clone().into_iter().rfold(Vec::new(), |mut acc, x| {
                acc.push(x);
                acc
            })
        );

        // Drain
        {
            let drain = map.drain();
            assert_fused(&drain);
            assert_eq!("[(B, 10), (D, 30)]", format!("{:?}", drain));
            assert_eq!(Some((Example4::D, 30)), drain.last());
        }
        assert!(map.is_empty());
        map.extend([(Example4::A, 1), (Example4::C, 2)]);
        map.extend([(Example4::C, 3), (Example4::D, 4)]);
        assert_eq!(
            vec![(Example4::A, 1), (Example4::C, 3), (Example4::D, 4)],
            map.into_iter().collect::<Vec<_>>()
        );

        // IntoIterArray
        let mut array_map: OrdinalArrayMap<Example4, usize, { Example4::ORDINAL_SIZE }> =
            OrdinalArrayMap::new();
        array_map.insert(Example4::B, 10);
        array_map.insert(Example4::D, 30);
        array_map.extend([(Example4::B, 10), (Example4::D, 30)]);
        for (_, v) in &mut array_map {
            *v += 1;
        }
        for (_, v) in &mut array_map {
            *v -= 1;
        }
        assert_fused(&array_map.clone().into_iter());
        assert_eq!((0, Some(4)), array_map.clone().into_iter().size_hint());
        assert_eq!(
            Some((Example4::D, 30)),
            array_map.clone().into_iter().last()
        );
        assert_eq!(
            expected,
            array_map
                .clone()
                .into_iter()
                .fold(Vec::new(), |mut acc, x| {
                    acc.push(x);
                    acc
                })
        );
        assert_eq!(
            expected_rev,
            array_map
                .clone()
                .into_iter()
                .rfold(Vec::new(), |mut acc, x| {
                    acc.push(x);
                    acc
                })
        );

        // IntoKeys / IntoValues on OrdinalMap
        let mut map = OrdinalMap::new();
        assert_eq!(
            Vec::<Example4>::new(),
            map.clone().into_keys().collect::<Vec<_>>()
        );
        assert_eq!(
            Vec::<usize>::new(),
            map.clone().into_values().collect::<Vec<_>>()
        );
        map.insert(Example4::B, 10);
        map.insert(Example4::D, 30);

        let into_keys = map.clone().into_keys();
        assert_fused(&into_keys);
        assert_eq!((0, Some(4)), into_keys.size_hint());
        assert_eq!("[B, D]", format!("{:?}", into_keys));
        assert_eq!(2, into_keys.clone().count());
        assert_eq!(Some(Example4::D), into_keys.clone().last());
        assert_eq!(Some(Example4::D), into_keys.clone().nth(1));
        assert_eq!(Some(Example4::B), into_keys.clone().nth_back(1));
        assert_eq!(
            vec![Example4::B, Example4::D],
            into_keys.clone().fold(Vec::new(), |mut acc, k| {
                acc.push(k);
                acc
            })
        );
        assert_eq!(
            vec![Example4::D, Example4::B],
            into_keys.rfold(Vec::new(), |mut acc, k| {
                acc.push(k);
                acc
            })
        );

        let into_values = map.clone().into_values();
        assert_fused(&into_values);
        assert_eq!((0, Some(4)), into_values.size_hint());
        assert_eq!("[10, 30]", format!("{:?}", into_values));
        assert_eq!(2, into_values.clone().count());
        assert_eq!(Some(30), into_values.clone().last());
        assert_eq!(Some(30), into_values.clone().nth(1));
        assert_eq!(Some(10), into_values.clone().nth_back(1));
        assert_eq!(
            vec![10, 30],
            into_values.clone().fold(Vec::new(), |mut acc, v| {
                acc.push(v);
                acc
            })
        );
        assert_eq!(
            vec![30, 10],
            into_values.rfold(Vec::new(), |mut acc, v| {
                acc.push(v);
                acc
            })
        );

        // IntoKeysArray / IntoValuesArray on OrdinalArrayMap
        let empty_array_map: OrdinalArrayMap<Example4, usize, { Example4::ORDINAL_SIZE }> =
            OrdinalArrayMap::new();
        assert_eq!(
            Vec::<Example4>::new(),
            empty_array_map.clone().into_keys().collect::<Vec<_>>()
        );
        assert_eq!(
            Vec::<usize>::new(),
            empty_array_map.into_values().collect::<Vec<_>>()
        );

        let into_keys_array = array_map.clone().into_keys();
        assert_fused(&into_keys_array);
        assert_eq!((0, Some(4)), into_keys_array.size_hint());
        assert_eq!("[B, D]", format!("{:?}", into_keys_array));
        assert_eq!(2, into_keys_array.clone().count());
        assert_eq!(Some(Example4::D), into_keys_array.clone().last());
        assert_eq!(Some(Example4::D), into_keys_array.clone().nth(1));
        assert_eq!(Some(Example4::B), into_keys_array.clone().nth_back(1));
        assert_eq!(
            vec![Example4::B, Example4::D],
            into_keys_array.clone().fold(Vec::new(), |mut acc, k| {
                acc.push(k);
                acc
            })
        );
        assert_eq!(
            vec![Example4::D, Example4::B],
            into_keys_array.rfold(Vec::new(), |mut acc, k| {
                acc.push(k);
                acc
            })
        );

        let into_values_array = array_map.into_values();
        assert_fused(&into_values_array);
        assert_eq!((0, Some(4)), into_values_array.size_hint());
        assert_eq!("[10, 30]", format!("{:?}", into_values_array));
        assert_eq!(2, into_values_array.clone().count());
        assert_eq!(Some(30), into_values_array.clone().last());
        assert_eq!(Some(30), into_values_array.clone().nth(1));
        assert_eq!(Some(10), into_values_array.clone().nth_back(1));
        assert_eq!(
            vec![10, 30],
            into_values_array.clone().fold(Vec::new(), |mut acc, v| {
                acc.push(v);
                acc
            })
        );
        assert_eq!(
            vec![30, 10],
            into_values_array.rfold(Vec::new(), |mut acc, v| {
                acc.push(v);
                acc
            })
        );

        // Debug bounds: IntoKeys does not require V: Debug; IntoValues does not require K: Debug.
        struct NoDebug;
        let mut map_no_debug_val: OrdinalMap<Example4, NoDebug> = OrdinalMap::new();
        map_no_debug_val.insert(Example4::B, NoDebug);
        assert_eq!("[B]", format!("{:?}", map_no_debug_val.into_keys()));

        let mut array_no_debug_val: OrdinalArrayMap<Example4, NoDebug, { Example4::ORDINAL_SIZE }> =
            OrdinalArrayMap::new();
        array_no_debug_val.insert(Example4::C, NoDebug);
        assert_eq!("[C]", format!("{:?}", array_no_debug_val.into_keys()));
    }
}

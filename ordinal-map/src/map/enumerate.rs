use std::iter::FusedIterator;
use std::marker::PhantomData;

use crate::iter_macros::impl_exact_size_iterator;
use crate::Ordinal;

pub(crate) struct OrdinalEnumerate<K, I> {
    pub(crate) next: usize,
    pub(crate) iter: I,
    _phantom: PhantomData<K>,
}

impl<K, I> OrdinalEnumerate<K, I> {
    pub(crate) fn new(iter: I, next: usize) -> Self {
        OrdinalEnumerate {
            next,
            iter,
            _phantom: PhantomData,
        }
    }
}

impl<K: Ordinal, I: ExactSizeIterator + DoubleEndedIterator> Iterator for OrdinalEnumerate<K, I> {
    type Item = (K, I::Item);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let v = self.iter.next()?;
        let k = K::from_ordinal(self.next).unwrap();
        self.next += 1;
        Some((k, v))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }

    #[inline]
    fn count(self) -> usize {
        self.iter.count()
    }

    #[inline]
    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        let v = self.iter.nth(n)?;
        let i = self.next + n;
        self.next = i + 1;
        let k = K::from_ordinal(i).unwrap();
        Some((k, v))
    }

    #[inline]
    fn fold<B, F>(self, init: B, mut f: F) -> B
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> B,
    {
        let mut next = self.next;
        self.iter.fold(init, |acc, v| {
            let k = K::from_ordinal(next).unwrap();
            next += 1;
            f(acc, (k, v))
        })
    }
}

impl<K: Ordinal, I: ExactSizeIterator + DoubleEndedIterator> ExactSizeIterator
    for OrdinalEnumerate<K, I>
{
    impl_exact_size_iterator!();
}

impl<K: Ordinal, I: ExactSizeIterator + DoubleEndedIterator> DoubleEndedIterator
    for OrdinalEnumerate<K, I>
{
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let v = self.iter.next_back()?;
        let k = K::from_ordinal(self.next + self.iter.len()).unwrap();
        Some((k, v))
    }

    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        let v = self.iter.nth_back(n)?;
        let k = K::from_ordinal(self.next + self.iter.len()).unwrap();
        Some((k, v))
    }

    #[inline]
    fn rfold<B, F>(self, init: B, mut f: F) -> B
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> B,
    {
        let mut end = self.next + self.iter.len();
        self.iter.rfold(init, |acc, v| {
            end -= 1;
            let k = K::from_ordinal(end).unwrap();
            f(acc, (k, v))
        })
    }
}

impl<K: Ordinal, I: ExactSizeIterator + DoubleEndedIterator + FusedIterator> FusedIterator
    for OrdinalEnumerate<K, I>
{
}

impl<K, I: Clone> Clone for OrdinalEnumerate<K, I> {
    #[inline]
    fn clone(&self) -> Self {
        OrdinalEnumerate {
            next: self.next,
            iter: self.iter.clone(),
            _phantom: PhantomData,
        }
    }
}

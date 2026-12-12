/// Implement [`Iterator`] methods by delegating to `self.iter`.
///
/// - `impl_iter!()`: direct delegation without item transformation.
/// - `impl_iter!(map)`: 1-to-1 delegation transforming items with `Self::map`.
/// - `impl_iter!(filter_map)`: filtering delegation transforming items with
///   `Self::filter_map`.
macro_rules! impl_iter {
    () => {
        #[inline]
        fn next(&mut self) -> Option<Self::Item> {
            self.iter.next()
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
        fn last(self) -> Option<Self::Item> {
            self.iter.last()
        }

        #[inline]
        fn nth(&mut self, n: usize) -> Option<Self::Item> {
            self.iter.nth(n)
        }

        #[inline]
        fn fold<B, F>(self, init: B, f: F) -> B
        where
            Self: Sized,
            F: FnMut(B, Self::Item) -> B,
        {
            self.iter.fold(init, f)
        }
    };
    (map) => {
        #[inline]
        fn next(&mut self) -> Option<Self::Item> {
            self.iter.next().map(Self::map)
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
        fn last(self) -> Option<Self::Item> {
            self.iter.last().map(Self::map)
        }

        #[inline]
        fn nth(&mut self, n: usize) -> Option<Self::Item> {
            self.iter.nth(n).map(Self::map)
        }

        #[inline]
        fn fold<B, F>(self, init: B, mut f: F) -> B
        where
            Self: Sized,
            F: FnMut(B, Self::Item) -> B,
        {
            self.iter.fold(init, |acc, item| f(acc, Self::map(item)))
        }
    };
    (filter_map) => {
        #[inline]
        fn next(&mut self) -> Option<Self::Item> {
            self.iter.find_map(Self::filter_map)
        }

        #[inline]
        fn size_hint(&self) -> (usize, Option<usize>) {
            (0, self.iter.size_hint().1)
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
            self.iter
                .fold(init, |acc, item| match Self::filter_map(item) {
                    Some(item) => f(acc, item),
                    None => acc,
                })
        }
    };
}

/// Implement [`DoubleEndedIterator`] methods by delegating to `self.iter`.
///
/// - `impl_double_ended_iter!()`: direct delegation without item transformation.
/// - `impl_double_ended_iter!(map)`: 1-to-1 delegation transforming items with `Self::map`.
/// - `impl_double_ended_iter!(filter_map)`: filtering delegation transforming items with
///   `Self::filter_map`.
macro_rules! impl_double_ended_iter {
    () => {
        #[inline]
        fn next_back(&mut self) -> Option<Self::Item> {
            self.iter.next_back()
        }

        #[inline]
        fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
            self.iter.nth_back(n)
        }

        #[inline]
        fn rfold<B, F>(self, init: B, f: F) -> B
        where
            Self: Sized,
            F: FnMut(B, Self::Item) -> B,
        {
            self.iter.rfold(init, f)
        }
    };
    (map) => {
        #[inline]
        fn next_back(&mut self) -> Option<Self::Item> {
            self.iter.next_back().map(Self::map)
        }

        #[inline]
        fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
            self.iter.nth_back(n).map(Self::map)
        }

        #[inline]
        fn rfold<B, F>(self, init: B, mut f: F) -> B
        where
            Self: Sized,
            F: FnMut(B, Self::Item) -> B,
        {
            self.iter.rfold(init, |acc, item| f(acc, Self::map(item)))
        }
    };
    (filter_map) => {
        #[inline]
        fn next_back(&mut self) -> Option<Self::Item> {
            while let Some(item) = self.iter.next_back() {
                if let Some(item) = Self::filter_map(item) {
                    return Some(item);
                }
            }
            None
        }

        #[inline]
        fn rfold<B, F>(self, init: B, mut f: F) -> B
        where
            Self: Sized,
            F: FnMut(B, Self::Item) -> B,
        {
            self.iter
                .rfold(init, |acc, item| match Self::filter_map(item) {
                    Some(item) => f(acc, item),
                    None => acc,
                })
        }
    };
}

/// Implement [`ExactSizeIterator`] methods by delegating to `self.iter`.
macro_rules! impl_exact_size_iterator {
    () => {
        #[inline]
        fn len(&self) -> usize {
            self.iter.len()
        }
    };
}

pub(crate) use impl_double_ended_iter;
pub(crate) use impl_exact_size_iterator;
pub(crate) use impl_iter;

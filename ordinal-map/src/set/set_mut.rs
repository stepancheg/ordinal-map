use std::marker::PhantomData;

use crate::set::array::ordinal_array_set_s;
use crate::set::set_ref::OrdinalSetRef;
use crate::Ordinal;

pub(crate) struct OrdinalSetMut<'a, T> {
    words: &'a mut [u64],
    _phantom: PhantomData<T>,
}

impl<'a, T> OrdinalSetMut<'a, T> {
    #[inline]
    pub(crate) fn clear(&mut self) {
        self.words.fill(0);
    }

    #[inline]
    pub(crate) fn is_empty_words(&self) -> bool {
        self.words.is_empty()
    }
}

impl<'a, T: Ordinal> OrdinalSetMut<'a, T> {
    #[inline]
    pub(crate) fn new(words: &'a mut [u64]) -> Self {
        debug_assert!(words.is_empty() || words.len() == ordinal_array_set_s::<T>());
        OrdinalSetMut {
            words,
            _phantom: PhantomData,
        }
    }

    #[inline]
    pub(crate) fn as_ref(&self) -> OrdinalSetRef<'_, T> {
        OrdinalSetRef::new(self.words)
    }

    #[inline]
    pub(crate) fn insert(&mut self, value: T) -> bool {
        debug_assert_eq!(self.words.len(), ordinal_array_set_s::<T>());
        let prev = self.as_ref().contains(&value);
        self.words[value.ordinal() / u64::BITS as usize] |=
            1 << (value.ordinal() % u64::BITS as usize);
        !prev
    }

    #[inline]
    pub(crate) fn remove(&mut self, value: &T) -> bool {
        let Some(word) = self.words.get_mut(value.ordinal() / u64::BITS as usize) else {
            return false;
        };
        let mask = 1 << (value.ordinal() % u64::BITS as usize);
        let prev = *word & mask != 0;
        *word &= !mask;
        prev
    }
}

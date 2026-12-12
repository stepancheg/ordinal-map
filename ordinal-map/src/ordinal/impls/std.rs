use std::cmp::Reverse;
use std::convert::Infallible;
use std::marker::PhantomData;
use std::num::Saturating;
use std::num::Wrapping;
use std::ops::Bound;
use std::ops::ControlFlow;
use std::task::Poll;

use crate::ordinal::impls::either_helper::EitherHelper;
use crate::Ordinal;

impl<A: Ordinal> Ordinal for Option<A> {
    const ORDINAL_SIZE: usize = EitherHelper::<(), A>::ORDINAL_SIZE;

    #[inline]
    fn ordinal(&self) -> usize {
        EitherHelper::<(), A>::ordinal(match self {
            None => EitherHelper::A(()),
            Some(a) => EitherHelper::B(a),
        })
    }

    #[inline]
    fn from_ordinal(ordinal: usize) -> Option<Self> {
        EitherHelper::<(), A>::from_ordinal(ordinal).map(|e| match e {
            EitherHelper::A(()) => None,
            EitherHelper::B(a) => Some(a),
        })
    }
}

impl<A: Ordinal, B: Ordinal> Ordinal for Result<A, B> {
    const ORDINAL_SIZE: usize = EitherHelper::<A, B>::ORDINAL_SIZE;

    #[inline]
    fn ordinal(&self) -> usize {
        EitherHelper::<A, B>::ordinal(match self {
            Ok(a) => EitherHelper::A(a),
            Err(b) => EitherHelper::B(b),
        })
    }

    #[inline]
    fn from_ordinal(ordinal: usize) -> Option<Self> {
        EitherHelper::<A, B>::from_ordinal(ordinal).map(|e| match e {
            EitherHelper::A(a) => Ok(a),
            EitherHelper::B(b) => Err(b),
        })
    }
}

impl Ordinal for Infallible {
    const ORDINAL_SIZE: usize = 0;

    fn ordinal(&self) -> usize {
        match *self {}
    }

    fn from_ordinal(_: usize) -> Option<Self> {
        None
    }
}

impl<T: ?Sized> Ordinal for PhantomData<T> {
    const ORDINAL_SIZE: usize = 1;

    #[inline]
    fn ordinal(&self) -> usize {
        0
    }

    #[inline]
    fn from_ordinal(ordinal: usize) -> Option<Self> {
        if ordinal == 0 {
            Some(PhantomData)
        } else {
            None
        }
    }
}

impl<B: Ordinal, C: Ordinal> Ordinal for ControlFlow<B, C> {
    const ORDINAL_SIZE: usize = EitherHelper::<C, B>::ORDINAL_SIZE;

    #[inline]
    fn ordinal(&self) -> usize {
        EitherHelper::<C, B>::ordinal(match self {
            ControlFlow::Continue(c) => EitherHelper::A(c),
            ControlFlow::Break(b) => EitherHelper::B(b),
        })
    }

    #[inline]
    fn from_ordinal(ordinal: usize) -> Option<Self> {
        EitherHelper::<C, B>::from_ordinal(ordinal).map(|e| match e {
            EitherHelper::A(c) => ControlFlow::Continue(c),
            EitherHelper::B(b) => ControlFlow::Break(b),
        })
    }
}

impl<T: Ordinal> Ordinal for Poll<T> {
    const ORDINAL_SIZE: usize = EitherHelper::<T, ()>::ORDINAL_SIZE;

    #[inline]
    fn ordinal(&self) -> usize {
        EitherHelper::<T, ()>::ordinal(match self {
            Poll::Ready(t) => EitherHelper::A(t),
            Poll::Pending => EitherHelper::B(()),
        })
    }

    #[inline]
    fn from_ordinal(ordinal: usize) -> Option<Self> {
        EitherHelper::<T, ()>::from_ordinal(ordinal).map(|e| match e {
            EitherHelper::A(t) => Poll::Ready(t),
            EitherHelper::B(()) => Poll::Pending,
        })
    }
}

impl<T: Ordinal> Ordinal for Bound<T> {
    const ORDINAL_SIZE: usize = EitherHelper::<T, Poll<T>>::ORDINAL_SIZE;

    #[inline]
    fn ordinal(&self) -> usize {
        const { <Bound<T> as Ordinal>::ORDINAL_SIZE };
        let inner = match self {
            Bound::Included(t) => EitherHelper::A(t),
            Bound::Excluded(t) => EitherHelper::B(t),
            Bound::Unbounded => return EitherHelper::<T, T>::ORDINAL_SIZE,
        };
        EitherHelper::<T, T>::ordinal(inner)
    }

    #[inline]
    fn from_ordinal(ordinal: usize) -> Option<Self> {
        EitherHelper::<T, Poll<T>>::from_ordinal(ordinal).map(|e| match e {
            EitherHelper::A(t) => Bound::Included(t),
            EitherHelper::B(Poll::Ready(t)) => Bound::Excluded(t),
            EitherHelper::B(Poll::Pending) => Bound::Unbounded,
        })
    }
}

impl<T: Ordinal> Ordinal for Wrapping<T> {
    const ORDINAL_SIZE: usize = T::ORDINAL_SIZE;

    #[inline]
    fn ordinal(&self) -> usize {
        self.0.ordinal()
    }

    #[inline]
    fn from_ordinal(ordinal: usize) -> Option<Self> {
        T::from_ordinal(ordinal).map(Wrapping)
    }
}

impl<T: Ordinal> Ordinal for Saturating<T> {
    const ORDINAL_SIZE: usize = T::ORDINAL_SIZE;

    #[inline]
    fn ordinal(&self) -> usize {
        self.0.ordinal()
    }

    #[inline]
    fn from_ordinal(ordinal: usize) -> Option<Self> {
        T::from_ordinal(ordinal).map(Saturating)
    }
}

impl<T: Ordinal> Ordinal for Reverse<T> {
    const ORDINAL_SIZE: usize = T::ORDINAL_SIZE;

    #[inline]
    fn ordinal(&self) -> usize {
        T::ORDINAL_SIZE - 1 - self.0.ordinal()
    }

    #[inline]
    fn from_ordinal(ordinal: usize) -> Option<Self> {
        if ordinal >= T::ORDINAL_SIZE {
            return None;
        }
        T::from_ordinal(T::ORDINAL_SIZE - 1 - ordinal).map(Reverse)
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Reverse;
    use std::convert::Infallible;
    use std::marker::PhantomData;
    use std::num::Saturating;
    use std::num::Wrapping;
    use std::ops::Bound;
    use std::ops::ControlFlow;
    use std::task::Poll;

    use crate as ordinal_map;
    use crate::tests::util::test_ordinal;
    use crate::tests::util::test_ordinal_no_ord;
    use crate::Ordinal;

    #[test]
    fn test_option() {
        test_ordinal([None, Some(false), Some(true)]);
    }

    #[test]
    fn test_result() {
        test_ordinal([
            Ok(false),
            Ok(true),
            Err(None),
            Err(Some(false)),
            Err(Some(true)),
        ]);
    }

    #[test]
    fn test_infallible() {
        test_ordinal::<Infallible>([]);
    }

    #[test]
    fn test_phantom_data() {
        test_ordinal([PhantomData::<str>]);

        #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
        struct NotOrdinal;

        #[derive(Ordinal, Debug, PartialEq, Eq, PartialOrd, Ord)]
        struct Tagged<T>(bool, PhantomData<T>);

        test_ordinal([
            Tagged::<NotOrdinal>(false, PhantomData),
            Tagged::<NotOrdinal>(true, PhantomData),
        ]);
    }

    #[test]
    fn test_control_flow() {
        test_ordinal_no_ord([
            ControlFlow::Continue(false),
            ControlFlow::Continue(true),
            ControlFlow::Break(None),
            ControlFlow::Break(Some(false)),
            ControlFlow::Break(Some(true)),
        ]);
        test_ordinal_no_ord::<ControlFlow<bool, Infallible>>([
            ControlFlow::Break(false),
            ControlFlow::Break(true),
        ]);
        test_ordinal_no_ord::<ControlFlow<Infallible, bool>>([
            ControlFlow::Continue(false),
            ControlFlow::Continue(true),
        ]);
    }

    #[test]
    fn test_poll() {
        test_ordinal([Poll::Ready(false), Poll::Ready(true), Poll::Pending]);
        test_ordinal::<Poll<Infallible>>([Poll::Pending]);
    }

    #[test]
    fn test_bound() {
        test_ordinal_no_ord([
            Bound::Included(false),
            Bound::Included(true),
            Bound::Excluded(false),
            Bound::Excluded(true),
            Bound::Unbounded,
        ]);
        test_ordinal_no_ord::<Bound<Infallible>>([Bound::Unbounded]);
    }

    #[test]
    fn test_wrapping() {
        test_ordinal((0..=255u8).map(Wrapping));
        test_ordinal::<Wrapping<Infallible>>([]);
    }

    #[test]
    fn test_saturating() {
        test_ordinal((0..=255u8).map(Saturating));
        test_ordinal::<Saturating<Infallible>>([]);
    }

    #[test]
    fn test_reverse() {
        test_ordinal([Reverse(true), Reverse(false)]);
        test_ordinal((0..=255u8).rev().map(Reverse));
        test_ordinal::<Reverse<()>>([Reverse(())]);
        test_ordinal::<Reverse<Infallible>>([]);
    }
}

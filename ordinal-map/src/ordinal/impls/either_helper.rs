use std::borrow::Borrow;

use crate::Ordinal;

/// Helper sum type used to implement [`Ordinal`] for standard sum enums
/// (`Option`, `Result`, `ControlFlow`, `Poll`, `Bound`, `Either`, etc.).
pub(crate) enum EitherHelper<A, B> {
    A(A),
    B(B),
}

impl<A: Ordinal, B: Ordinal> EitherHelper<A, B> {
    pub(crate) const ORDINAL_SIZE: usize = A::ORDINAL_SIZE.checked_add(B::ORDINAL_SIZE).unwrap();

    #[inline]
    pub(crate) fn ordinal(this: EitherHelper<impl Borrow<A>, impl Borrow<B>>) -> usize {
        const { EitherHelper::<A, B>::ORDINAL_SIZE };
        match this {
            EitherHelper::A(a) => a.borrow().ordinal(),
            EitherHelper::B(b) => A::ORDINAL_SIZE + b.borrow().ordinal(),
        }
    }

    #[inline]
    pub(crate) fn from_ordinal(ordinal: usize) -> Option<EitherHelper<A, B>> {
        const { EitherHelper::<A, B>::ORDINAL_SIZE };
        if ordinal < A::ORDINAL_SIZE {
            Some(EitherHelper::A(A::from_ordinal(ordinal).unwrap()))
        } else {
            B::from_ordinal(ordinal - A::ORDINAL_SIZE).map(EitherHelper::B)
        }
    }
}

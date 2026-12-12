#![cfg(feature = "either")]

use either::Either;

use crate::ordinal::impls::either_helper::EitherHelper;
use crate::Ordinal;

impl<A: Ordinal, B: Ordinal> Ordinal for Either<A, B> {
    const ORDINAL_SIZE: usize = EitherHelper::<A, B>::ORDINAL_SIZE;

    #[inline]
    fn ordinal(&self) -> usize {
        EitherHelper::<A, B>::ordinal(match self {
            Either::Left(a) => EitherHelper::A(a),
            Either::Right(b) => EitherHelper::B(b),
        })
    }

    #[inline]
    fn from_ordinal(ordinal: usize) -> Option<Self> {
        EitherHelper::<A, B>::from_ordinal(ordinal).map(|e| match e {
            EitherHelper::A(a) => Either::Left(a),
            EitherHelper::B(b) => Either::Right(b),
        })
    }
}

#[cfg(test)]
mod tests {
    use either::Either;

    use crate::tests::util::test_ordinal;

    #[test]
    fn test_either() {
        test_ordinal([Either::Left(false), Either::Left(true), Either::Right(())]);
    }
}

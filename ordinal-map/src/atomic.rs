use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::marker::PhantomData;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use crate::Ordinal;

/// [`Ordinal`] stored in [`AtomicUsize`].
///
/// # Example
///
/// ```
/// # use std::sync::atomic::Ordering;
/// # use ordinal_map::AtomicOrdinal;
/// # use ordinal_map_derive::Ordinal;
///
/// #[derive(Ordinal)]
/// enum Color {
///     Red,
///     Green,
///     Blue,
/// }
///
/// let a = AtomicOrdinal::new(Color::Red);
/// let ret = a.compare_exchange(
///     Color::Red,
///     Color::Blue,
///     Ordering::Relaxed,
///     Ordering::Relaxed,
/// );
/// assert!(ret.is_ok());
/// ```
pub struct AtomicOrdinal<T> {
    atomic: AtomicUsize,
    _marker: PhantomData<T>,
}

impl<T: Ordinal + Debug> Debug for AtomicOrdinal<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let v = self.load(Ordering::Relaxed);
        Debug::fmt(&v, f)
    }
}

/// Default is [`T::default()`](Default::default).
impl<T: Ordinal + Default> Default for AtomicOrdinal<T> {
    #[inline]
    fn default() -> Self {
        AtomicOrdinal::new(T::default())
    }
}

impl<T: Ordinal> From<T> for AtomicOrdinal<T> {
    #[inline]
    fn from(value: T) -> Self {
        AtomicOrdinal::new(value)
    }
}

impl<T: Ordinal> AtomicOrdinal<T> {
    /// Store an ordinal value inside [`AtomicUsize`].
    #[inline]
    pub fn new(value: T) -> Self {
        Self {
            atomic: AtomicUsize::new(value.ordinal()),
            _marker: PhantomData,
        }
    }

    /// Consumes the atomic and returns the contained value.
    ///
    /// See [`AtomicUsize::into_inner`].
    #[inline]
    pub fn into_inner(self) -> T {
        T::from_ordinal(self.atomic.into_inner()).unwrap()
    }

    /// Load an ordinal value from [`AtomicUsize`].
    ///
    /// See [`AtomicUsize::load`].
    #[inline]
    pub fn load(&self, ordering: Ordering) -> T {
        T::from_ordinal(self.atomic.load(ordering)).unwrap()
    }

    /// Store the ordinal value in [`AtomicUsize`].
    ///
    /// See [`AtomicUsize::store`].
    #[inline]
    pub fn store(&self, value: T, ordering: Ordering) {
        self.atomic.store(value.ordinal(), ordering);
    }

    /// Stores a value into the atomic, returning the previous value.
    ///
    /// See [`AtomicUsize::swap`].
    #[inline]
    pub fn swap(&self, value: T, ordering: Ordering) -> T {
        T::from_ordinal(self.atomic.swap(value.ordinal(), ordering)).unwrap()
    }

    /// Compare exchange.
    ///
    /// See [`AtomicUsize::compare_exchange`].
    #[inline]
    pub fn compare_exchange(
        &self,
        old: T,
        new: T,
        success: Ordering,
        failure: Ordering,
    ) -> Result<T, T> {
        let old_ord = old.ordinal();
        let new_ord = new.ordinal();
        let res = self
            .atomic
            .compare_exchange(old_ord, new_ord, success, failure);
        match res {
            Ok(v) => Ok(T::from_ordinal(v).unwrap()),
            Err(v) => Err(T::from_ordinal(v).unwrap()),
        }
    }

    /// Compare exchange weak.
    ///
    /// See [`AtomicUsize::compare_exchange_weak`].
    #[inline]
    pub fn compare_exchange_weak(
        &self,
        old: T,
        new: T,
        success: Ordering,
        failure: Ordering,
    ) -> Result<T, T> {
        let old_ord = old.ordinal();
        let new_ord = new.ordinal();
        let res = self
            .atomic
            .compare_exchange_weak(old_ord, new_ord, success, failure);
        match res {
            Ok(v) => Ok(T::from_ordinal(v).unwrap()),
            Err(v) => Err(T::from_ordinal(v).unwrap()),
        }
    }

    // `fetch_update` is intentionally omitted because `AtomicUsize::fetch_update` is deprecated
    // in favor of `try_update`.

    /// Fetches and conditionally updates the value.
    ///
    /// See [`AtomicUsize::try_update`].
    #[inline]
    pub fn try_update(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        mut f: impl FnMut(T) -> Option<T>,
    ) -> Result<T, T> {
        // Use `fetch_update` rather than `try_update` (stabilized in Rust 1.95)
        // for compatibility with older Rust versions; `fetch_update` was deprecated in Rust 1.99.
        #[allow(deprecated)]
        let res = self.atomic.fetch_update(set_order, fetch_order, |prev| {
            f(T::from_ordinal(prev).unwrap()).map(|next| next.ordinal())
        });
        match res {
            Ok(v) => Ok(T::from_ordinal(v).unwrap()),
            Err(v) => Err(T::from_ordinal(v).unwrap()),
        }
    }

    /// Fetches and updates the value.
    ///
    /// See [`AtomicUsize::update`].
    #[inline]
    pub fn update(
        &self,
        set_order: Ordering,
        fetch_order: Ordering,
        mut f: impl FnMut(T) -> T,
    ) -> T {
        // Delegate to `try_update` rather than `AtomicUsize::update` (stabilized in Rust 1.95)
        // for compatibility with older Rust versions.
        match self.try_update(set_order, fetch_order, |prev| Some(f(prev))) {
            Ok(v) => v,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;
    use std::sync::Arc;
    use std::thread;

    use crate as ordinal_map;
    use crate::AtomicOrdinal;
    use crate::Ordinal;

    // Intentionally not Copy or Clone to verify AtomicOrdinal does not require them.
    #[derive(Ordinal, Debug, PartialEq, Eq, Default)]
    enum Color {
        #[default]
        Red,
        Green,
        Blue,
    }

    #[test]
    fn test_from_and_into_inner() {
        let a = AtomicOrdinal::from(Color::Green);
        assert_eq!(a.load(Ordering::Relaxed), Color::Green);
        assert_eq!(a.into_inner(), Color::Green);
    }

    #[test]
    fn test_default_and_debug() {
        let a: AtomicOrdinal<Color> = AtomicOrdinal::default();
        assert_eq!(format!("{:?}", a), "Red");
        assert_eq!(a.into_inner(), Color::Red);
    }

    #[test]
    fn test_store_load_swap() {
        let a = AtomicOrdinal::new(Color::Red);
        a.store(Color::Green, Ordering::Release);
        assert_eq!(a.load(Ordering::Acquire), Color::Green);
        assert_eq!(a.swap(Color::Blue, Ordering::AcqRel), Color::Green);
        assert_eq!(a.into_inner(), Color::Blue);
    }

    #[test]
    fn test_compare_exchange() {
        let a = AtomicOrdinal::new(Color::Red);
        assert_eq!(
            a.compare_exchange(
                Color::Green,
                Color::Blue,
                Ordering::SeqCst,
                Ordering::SeqCst
            ),
            Err(Color::Red)
        );
        assert_eq!(
            a.compare_exchange(Color::Red, Color::Blue, Ordering::SeqCst, Ordering::SeqCst),
            Ok(Color::Red)
        );
        assert_eq!(a.load(Ordering::SeqCst), Color::Blue);
    }

    #[test]
    fn test_compare_exchange_weak() {
        let a = AtomicOrdinal::new(Color::Red);
        assert_eq!(
            a.compare_exchange_weak(
                Color::Green,
                Color::Blue,
                Ordering::SeqCst,
                Ordering::SeqCst
            ),
            Err(Color::Red)
        );

        let prev = loop {
            match a.compare_exchange_weak(
                Color::Red,
                Color::Green,
                Ordering::SeqCst,
                Ordering::Relaxed,
            ) {
                Ok(prev) => break prev,
                Err(cur) => assert_eq!(cur, Color::Red),
            }
        };
        assert_eq!(prev, Color::Red);
        assert_eq!(a.into_inner(), Color::Green);
    }

    #[test]
    fn test_try_update() {
        let a = AtomicOrdinal::new(Color::Red);
        assert_eq!(
            a.try_update(Ordering::SeqCst, Ordering::SeqCst, |_| None),
            Err(Color::Red)
        );
        assert_eq!(
            a.try_update(Ordering::SeqCst, Ordering::SeqCst, |c| match c {
                Color::Red => Some(Color::Green),
                _ => None,
            }),
            Ok(Color::Red)
        );
        assert_eq!(a.load(Ordering::SeqCst), Color::Green);

        assert_eq!(
            a.try_update(Ordering::SeqCst, Ordering::SeqCst, |c| match c {
                Color::Red => Some(Color::Blue),
                _ => None,
            }),
            Err(Color::Green)
        );
        assert_eq!(
            a.try_update(Ordering::SeqCst, Ordering::SeqCst, |c| match c {
                Color::Green => Some(Color::Blue),
                _ => None,
            }),
            Ok(Color::Green)
        );
        assert_eq!(a.into_inner(), Color::Blue);
    }

    #[test]
    fn test_update() {
        let a = AtomicOrdinal::new(Color::Red);
        let next = |c| match c {
            Color::Red => Color::Green,
            Color::Green => Color::Blue,
            Color::Blue => Color::Red,
        };
        assert_eq!(
            a.update(Ordering::SeqCst, Ordering::SeqCst, next),
            Color::Red
        );
        assert_eq!(
            a.update(Ordering::SeqCst, Ordering::SeqCst, next),
            Color::Green
        );
        assert_eq!(a.into_inner(), Color::Blue);
    }

    #[test]
    fn test_concurrent_update() {
        let counter = Arc::new(AtomicOrdinal::new(0u8));
        let mut handles = Vec::new();
        for _ in 0..4 {
            let counter = Arc::clone(&counter);
            handles.push(thread::spawn(move || {
                for _ in 0..50 {
                    counter.update(Ordering::AcqRel, Ordering::Acquire, |v| v.wrapping_add(1));
                }
            }));
        }
        for handle in handles {
            handle.join().unwrap();
        }
        assert_eq!(counter.load(Ordering::SeqCst), 200);
    }
}

#![deny(rustdoc::broken_intra_doc_links)]
#![deny(missing_docs)]
#![deny(unreachable_pub)]
// For cargo-rdme.
#![allow(rustdoc::redundant_explicit_links)]

//! The library provides the [`Ordinal`](crate::Ordinal) trait to map finite types
//! to `usize` values in `0..T::ORDINAL_SIZE`, a proc-macro to derive `Ordinal` for
//! structs and enums, and efficient collections and utilities built on top of it.
//!
//! # What is provided
//!
//! - [`Ordinal`](crate::Ordinal) trait and `#[derive(Ordinal)]` macro for structs
//!   and enums, with built-in implementations for primitives (`bool`, `u8`, `i8`,
//!   `u16`, `i16`, `u32`, `i32`, `char`), `NonZero*`, `Wrapping`, `Saturating`,
//!   `Ordering`, `Reverse`, `Infallible`, `PhantomData`, `Option`, `Result`,
//!   `ControlFlow`, `Poll`, `Bound`, `Box`, tuples, arrays, and `either::Either`
//!   (behind the `either` feature).
//! - [`OrdinalValues`](crate::OrdinalValues) (`Ordinal::all_values`): iterator over
//!   all values of a type in ordinal order.
//! - [`AtomicOrdinal`](crate::AtomicOrdinal): store any `Ordinal` value in an `AtomicUsize`.
//!
//! ## Maps ([`map`](crate::map))
//!
//! Constant-time lookup maps keyed by `Ordinal` types:
//!
//! - [`OrdinalMap`](crate::map::OrdinalMap): sparse, heap-allocated.
//! - [`OrdinalArrayMap`](crate::map::OrdinalArrayMap): sparse, stack-allocated.
//! - [`OrdinalTotalMap`](crate::map::total::OrdinalTotalMap): total (value for every key), heap-allocated.
//! - [`OrdinalTotalArrayMap`](crate::map::total::OrdinalTotalArrayMap): total, stack-allocated.
//!
//! ## Sets ([`set`](crate::set))
//!
//! Constant-time bitsets for `Ordinal` types:
//!
//! - [`OrdinalSet`](crate::set::OrdinalSet): inline `u64` up to 64 values, heap-allocated for larger types.
//! - [`OrdinalSet64`](crate::set::OrdinalSet64): stack-allocated `u64` bitset for types with at most 64 values.
//! - [`OrdinalArraySet`](crate::set::OrdinalArraySet): stack-allocated `[u64; S]` bitset.
//!
//! # Example
//!
//! ```
//! use ordinal_map::map::total::OrdinalTotalMap;
//! #[derive(ordinal_map::Ordinal)]
//! enum ErrorCategory {
//!     Network,
//!     Disk,
//!     Logic,
//! }
//!
//! fn classify_error(error: &str) -> ErrorCategory {
//!     // ...
//! #  ErrorCategory::Network
//! }
//!
//! let mut error_counts: OrdinalTotalMap<ErrorCategory, u64> = OrdinalTotalMap::default();
//!
//! # let errors = [""; 0];
//! for error in &errors {
//!     let category = classify_error(error);
//!     error_counts[&category] += 1;
//! }
//! ```

#[cfg(test)]
#[macro_use(quickcheck)]
extern crate quickcheck_macros;

pub(crate) mod array_as_mut;
pub(crate) mod array_builder;
pub(crate) mod array_from_iter;
mod atomic;
pub(crate) mod iter_macros;
pub mod map;
mod ordinal;
pub mod set;
pub(crate) mod tests;
mod values;

pub use atomic::AtomicOrdinal;
pub use ordinal::traits::Ordinal;
pub use ordinal_map_derive::Ordinal;
pub use values::OrdinalValues;

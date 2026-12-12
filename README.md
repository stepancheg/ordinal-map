# `Ordinal` types and collections

<!-- cargo-rdme start -->

The library provides the `Ordinal` trait to map finite types
to `usize` values in `0..T::ORDINAL_SIZE`, a proc-macro to derive `Ordinal` for
structs and enums, and efficient collections and utilities built on top of it.

## What is provided

- `Ordinal` trait and `#[derive(Ordinal)]` macro for structs
  and enums, with built-in implementations for primitives (`bool`, `u8`, `i8`,
  `u16`, `i16`, `u32`, `i32`, `char`), `NonZero*`, `Wrapping`, `Saturating`,
  `Ordering`, `Reverse`, `Infallible`, `PhantomData`, `Option`, `Result`,
  `ControlFlow`, `Poll`, `Bound`, `Box`, tuples, arrays, and `either::Either`
  (behind the `either` feature).
- `OrdinalValues` (`Ordinal::all_values`): iterator over
  all values of a type in ordinal order.
- `AtomicOrdinal`: store any `Ordinal` value in an `AtomicUsize`.

### Maps (`map`)

Constant-time lookup maps keyed by `Ordinal` types:

- `OrdinalMap`: sparse, heap-allocated.
- `OrdinalArrayMap`: sparse, stack-allocated.
- `OrdinalTotalMap`: total (value for every key), heap-allocated.
- `OrdinalTotalArrayMap`: total, stack-allocated.

### Sets (`set`)

Constant-time bitsets for `Ordinal` types:

- `OrdinalSet`: inline `u64` up to 64 values, heap-allocated for larger types.
- `OrdinalSet64`: stack-allocated `u64` bitset for types with at most 64 values.
- `OrdinalArraySet`: stack-allocated `[u64; S]` bitset.

## Example

```rust
use ordinal_map::map::total::OrdinalTotalMap;
#[derive(ordinal_map::Ordinal)]
enum ErrorCategory {
    Network,
    Disk,
    Logic,
}

fn classify_error(error: &str) -> ErrorCategory {
    // ...
}

let mut error_counts: OrdinalTotalMap<ErrorCategory, u64> = OrdinalTotalMap::default();

for error in &errors {
    let category = classify_error(error);
    error_counts[&category] += 1;
}
```

<!-- cargo-rdme end -->

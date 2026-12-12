//! Constant time lookup map implementations where keys implement
//! the [`Ordinal`](crate::Ordinal) trait.

pub(crate) mod array_map;
pub(crate) mod entry;
pub(crate) mod enumerate;
pub(crate) mod iter;
pub(crate) mod map;
pub mod total;

pub use array_map::OrdinalArrayMap;
pub use entry::Entry;
pub use entry::OccupiedEntry;
pub use entry::VacantEntry;
pub use iter::Drain;
pub use iter::IntoIter;
pub use iter::IntoIterArray;
pub use iter::IntoKeys;
pub use iter::IntoKeysArray;
pub use iter::IntoValues;
pub use iter::IntoValuesArray;
pub use iter::Iter;
pub use iter::IterMut;
pub use iter::Keys;
pub use iter::Values;
pub use iter::ValuesMut;
pub use map::OrdinalMap;

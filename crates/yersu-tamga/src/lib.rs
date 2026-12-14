//! Grow-log (tamga) types and in-memory journal storage.
//!
//! Does not do: call models or tools; no persistent storage yet.

pub mod entry;
pub mod journal;

pub use entry::{Entry, Event};
pub use journal::{Journal, JournalError};

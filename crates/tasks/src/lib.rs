//! The Tasks Context: Tasks as Markdown files, each named by its
//! Item ID (ADR-0021).
//!
//! Owns every Tasks rule; clients only render and forward input. The crate is
//! plain Rust with no FFI concerns; foreign-language clients go through
//! `penta-bindings`.

mod due;
mod notifications;
mod query;
mod quick_add;
mod store;
pub mod sync;

pub use due::{Day, DayName, Due, DueLabel, Now, TimeOfDay, Urgency};
pub use notifications::{DueNotification, NotifyAt};
pub use penta_base::files::{DiskFiles, Files, Listed, MemoryFiles, Stamp};
pub use penta_search::Snippet;
pub use query::{Query, QueryError, complete_tag, typed as typed_query};
pub use quick_add::{QuickAdd, QuickShortcut, ShortcutMeaning, TagQuery};
pub use store::{
    Blocker, Direction, Error, Filter, FilterSort, FilterSortKey, Found, Group, NewTask, Row, Task,
    Tasks,
};

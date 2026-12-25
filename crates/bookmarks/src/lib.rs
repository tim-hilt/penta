//! The Bookmarks Context: Bookmarks as Markdown files, each named by its Item
//! ID (Bookmarks ADR-0002).
//!
//! Owns every Bookmarks rule; clients only download pages and show the result.
//! The crate is plain Rust with no FFI concerns; foreign-language clients go
//! through `penta-bindings`.

mod address;
mod article;
mod article_text;
mod extract;
mod html;
mod images;
mod state;
mod store;
pub mod sync;

pub use address::{is_document, typed as typed_address};
pub use article::{Article, read_article};
pub use article_text::{ArticleText, TextLink};
pub use extract::{Details, extract};
pub use penta_base::files::{DiskFiles, Files, MemoryFiles};
pub use penta_search::Snippet;
pub use state::{Anchor, Highlight, Markup, PageComment, Place, Rgb};
pub use store::{ArticleProgress, Bookmark, Bookmarks, Found, Saved};

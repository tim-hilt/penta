//! The Bookmarks surface of the web exports (`interface/bookmarks.bind`), mirroring
//! `crates/bindings/src/bookmarks.rs` for what the web app does: Save, list, Tags, Article.
//!
//! The store works on files in memory as the Notes' does, but the client does
//! not hand in the images: it reads them from its storage when shown, and
//! unloads those the store wrote once they are saved. Offsets are `u32` and colors `0xRRGGBB`,
//! as JavaScript has numbers, not the core's `u64`s.

use crate::search::ArticleMatch;
use penta_base::highlight_colors::{HighlightColor, Preferences};
use penta_bookmarks::{
    Anchor, Bookmarks, Details, Files, Highlight, MemoryFiles, PageComment, Place, Rgb,
    Saved as Kept,
};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// Why the Bookmarks couldn't be read or saved: the message of the failure.
#[derive(Debug)]
pub struct BookmarksError(String);

impl std::fmt::Display for BookmarksError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<std::io::Error> for BookmarksError {
    fn from(e: std::io::Error) -> Self {
        Self(e.to_string())
    }
}

/// `strings` as the core takes them.
fn owned(strings: Vec<&str>) -> Vec<String> {
    strings.into_iter().map(str::to_owned).collect()
}

/// `0xRRGGBB` as the core's color.
fn color(packed: u32) -> Result<Rgb, BookmarksError> {
    Rgb::unpacked(packed.into()).ok_or_else(|| BookmarksError("not a color".to_owned()))
}

/// A Bookmark and its details, see `penta_bookmarks::Bookmark`; its progress laid flat.
pub struct Bookmark {
    pub id: String,
    pub address: String,
    pub title: String,
    pub site: String,
    pub cover: Option<String>,
    pub excerpt: String,
    pub author: String,
    pub published: String,
    pub saved: String,
    pub has_article: bool,
    pub tags: Vec<String>,
    pub percent: Option<u8>,
    pub offset: Option<u32>,
    pub last_read: Option<f64>,
}

impl From<penta_bookmarks::Bookmark> for Bookmark {
    fn from(b: penta_bookmarks::Bookmark) -> Self {
        Self {
            id: b.id,
            address: b.address,
            title: b.title,
            site: b.site,
            cover: b.cover,
            excerpt: b.excerpt,
            author: b.author,
            published: b.published,
            saved: b.saved,
            has_article: b.has_article,
            tags: b.tags,
            percent: b.progress.map(|p| p.percent),
            offset: b.progress.map(|p| p.offset as u32),
            last_read: b.progress.map(|p| p.last_read as f64),
        }
    }
}

/// What Saving gave, see `penta_bookmarks::Saved`.
pub struct Saved {
    pub bookmark: Bookmark,
    pub existing: bool,
}

impl From<Kept> for Saved {
    fn from(saved: Kept) -> Self {
        Self {
            bookmark: saved.bookmark.into(),
            existing: saved.existing,
        }
    }
}

/// An image downloaded for a Bookmark, by its address.
pub struct DownloadedImage {
    pub address: String,
    pub bytes: Vec<u8>,
}

/// `images` as the core takes them.
fn by_address(images: Vec<DownloadedImage>) -> HashMap<String, Vec<u8>> {
    images.into_iter().map(|i| (i.address, i.bytes)).collect()
}

/// A passage of an Article marked in a color; its offsets are UTF-16, into the Article's Markdown.
pub struct ArticleHighlight {
    pub id: String,
    pub start: u32,
    pub end: u32,
    pub quoted_text: String,
    pub rgb: u32,
    pub comment: Option<String>,
}

impl From<Highlight> for ArticleHighlight {
    fn from(h: Highlight) -> Self {
        Self {
            id: h.id,
            start: h.anchor.start as u32,
            end: h.anchor.end as u32,
            quoted_text: h.quoted_text,
            rgb: h.color.packed() as u32,
            comment: h.comment,
        }
    }
}

/// A Comment on a spot of an Article, `offset` being UTF-16, into its Markdown.
pub struct ArticleComment {
    pub id: String,
    pub offset: u32,
    pub text: String,
}

impl From<PageComment> for ArticleComment {
    fn from(c: PageComment) -> Self {
        Self {
            id: c.id,
            offset: c.place.offset as u32,
            text: c.text,
        }
    }
}

/// One of the Highlight Colors to choose from.
pub struct PaletteColor {
    pub id: String,
    pub rgb: u32,
}

/// The Highlight Colors to choose from and the one new Highlights get.
pub struct Palette {
    pub colors: Vec<PaletteColor>,
    pub default_id: String,
}

/// The Highlight Colors that the file `bytes` holds; the built-in ones where there is none.
pub fn highlight_palette(bytes: Option<&[u8]>) -> Palette {
    let chosen = Preferences::decode(bytes).highlight_colors();
    let color = |c: HighlightColor| PaletteColor {
        id: c.id,
        rgb: c.rgb.packed() as u32,
    };
    Palette {
        default_id: chosen.default_color.id,
        colors: chosen.colors.into_iter().map(color).collect(),
    }
}

/// The folder the Bookmarks are kept in, in the app's storage.
pub fn folder() -> String {
    Bookmarks::FOLDER.to_owned()
}

/// The files to load, by their paths in the app's storage, `*` standing for any name.
pub fn text_files() -> Vec<String> {
    Bookmarks::text_files()
}

/// The Bookmarks, see `penta_bookmarks::Bookmarks`. What the interface file says about it; each
/// method is the core's, with the error as the bindings tell it.
pub struct BookmarkStore {
    files: Arc<MemoryFiles>,
    pub(crate) bookmarks: Bookmarks,
}

impl BookmarkStore {
    pub fn new() -> Self {
        let files = Arc::new(MemoryFiles::default());
        let bookmarks = Bookmarks::open_in(files.clone(), Bookmarks::FOLDER);
        Self { files, bookmarks }
    }

    pub fn load_file(&self, path: &str, text: &str) {
        self.files.load(Path::new(path), text.to_owned());
    }

    pub fn unload_file(&self, path: &str) {
        self.files.unload(Path::new(path));
    }

    pub fn take_changes(&self) -> Vec<String> {
        (self.files.take_changes().into_iter())
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }

    pub fn file_bytes(&self, path: &str) -> Option<Vec<u8>> {
        self.files.read_bytes(Path::new(path)).ok()
    }

    pub fn save(
        &self,
        address: &str,
        details: Details,
        title: &str,
        tags: Vec<&str>,
        article: Option<&str>,
        images: Vec<DownloadedImage>,
    ) -> Result<Saved, BookmarksError> {
        let images = by_address(images);
        let saved =
            (self.bookmarks).save(address, &details, title, &owned(tags), article, &images)?;
        Ok(saved.into())
    }

    pub fn settle(&self, changed: Vec<&str>) -> Result<(), BookmarksError> {
        self.bookmarks.settle(&owned(changed)).map(drop)?;
        Ok(())
    }

    pub fn bookmarks(&self) -> Result<Vec<Bookmark>, BookmarksError> {
        Ok(self.bookmarks.list()?.into_iter().map(Into::into).collect())
    }

    pub fn tags_in_use(&self) -> Result<Vec<String>, BookmarksError> {
        Ok(self.bookmarks.tags_in_use()?)
    }

    pub fn bookmarks_tagged(&self, tag: &str) -> Result<Vec<Bookmark>, BookmarksError> {
        let rows = self.bookmarks.list_tagged(tag)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    pub fn read(&self, id: &str) -> Result<Bookmark, BookmarksError> {
        Ok(self.bookmarks.read(id)?.into())
    }

    pub fn read_article(&self, id: &str) -> Result<String, BookmarksError> {
        Ok(self.bookmarks.read_article(id)?)
    }

    pub fn search_article(
        &self,
        id: &str,
        query: &str,
    ) -> Result<Vec<ArticleMatch>, BookmarksError> {
        let found = self.bookmarks.search_article(id, query)?;
        Ok(found.into_iter().map(Into::into).collect())
    }

    pub fn save_progress(&self, id: &str, offset: u32) -> Result<Bookmark, BookmarksError> {
        Ok(self.bookmarks.save_progress(id, offset.into())?.into())
    }

    pub fn highlights(&self, id: &str) -> Result<Vec<ArticleHighlight>, BookmarksError> {
        let markup = self.bookmarks.markup(id)?;
        Ok(markup.highlights.into_iter().map(Into::into).collect())
    }

    pub fn page_comments(&self, id: &str) -> Result<Vec<ArticleComment>, BookmarksError> {
        let markup = self.bookmarks.markup(id)?;
        Ok(markup.page_comments.into_iter().map(Into::into).collect())
    }

    pub fn add_highlight(
        &self,
        id: &str,
        start: u32,
        end: u32,
        quoted_text: &str,
        rgb: u32,
        created: f64,
    ) -> Result<ArticleHighlight, BookmarksError> {
        let anchor = Anchor {
            start: start.into(),
            end: end.into(),
        };
        let added =
            (self.bookmarks).add_highlight(id, anchor, quoted_text, color(rgb)?, created as u64)?;
        Ok(added.into())
    }

    pub fn set_highlight_color(
        &self,
        id: &str,
        highlight: &str,
        rgb: u32,
    ) -> Result<(), BookmarksError> {
        Ok(self
            .bookmarks
            .set_highlight_color(id, highlight, color(rgb)?)?)
    }

    pub fn set_highlight_comment(
        &self,
        id: &str,
        highlight: &str,
        comment: &str,
    ) -> Result<(), BookmarksError> {
        Ok(self
            .bookmarks
            .set_highlight_comment(id, highlight, comment)?)
    }

    pub fn remove_highlight(&self, id: &str, highlight: &str) -> Result<(), BookmarksError> {
        Ok(self.bookmarks.remove_highlight(id, highlight)?)
    }

    pub fn add_page_comment(
        &self,
        id: &str,
        offset: u32,
        created: f64,
    ) -> Result<ArticleComment, BookmarksError> {
        let place = Place {
            offset: offset.into(),
        };
        Ok((self.bookmarks)
            .add_page_comment(id, place, created as u64)?
            .into())
    }

    pub fn set_page_comment_text(
        &self,
        id: &str,
        comment: &str,
        text: &str,
    ) -> Result<(), BookmarksError> {
        Ok(self.bookmarks.set_page_comment_text(id, comment, text)?)
    }

    pub fn remove_page_comment(&self, id: &str, comment: &str) -> Result<(), BookmarksError> {
        Ok(self.bookmarks.remove_page_comment(id, comment)?)
    }

    pub fn rename(&self, id: &str, title: &str) -> Result<Bookmark, BookmarksError> {
        Ok(self.bookmarks.rename(id, title)?.into())
    }

    pub fn set_tags(&self, id: &str, tags: Vec<&str>) -> Result<Bookmark, BookmarksError> {
        Ok(self.bookmarks.set_tags(id, &owned(tags))?.into())
    }

    pub fn remove_tag_everywhere(&self, tag: &str) -> Result<(), BookmarksError> {
        Ok(self.bookmarks.remove_tag_everywhere(tag)?)
    }

    pub fn add_article(
        &self,
        id: &str,
        article: &str,
        images: Vec<DownloadedImage>,
    ) -> Result<Bookmark, BookmarksError> {
        let added = self
            .bookmarks
            .add_article(id, article, &by_address(images))?;
        Ok(added.into())
    }

    pub fn drop_article(&self, id: &str) -> Result<Bookmark, BookmarksError> {
        Ok(self.bookmarks.drop_article(id)?.into())
    }

    pub fn delete(&self, id: &str) -> Result<(), BookmarksError> {
        Ok(self.bookmarks.delete(id)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palette_is_the_built_in_colors_with_yellow_the_default_where_there_is_no_file() {
        let palette = highlight_palette(None);
        let names: Vec<_> = palette.colors.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(names, ["Yellow", "Green", "Blue", "Pink", "Purple", "Red"]);
        assert_eq!(palette.default_id, "Yellow");
        assert_eq!(palette.colors[0].rgb, 0xFFEB3C);
    }

    #[test]
    fn the_palette_offers_a_custom_color_and_default_of_the_file() {
        let file =
            br#"{"default_color":"0000000000001-a","custom_colors":{"0000000000001-a":32896}}"#;
        let palette = highlight_palette(Some(file));
        assert_eq!(palette.default_id, "0000000000001-a");
        assert_eq!(palette.colors.last().map(|c| c.rgb), Some(32896));
    }

    #[test]
    fn a_page_is_saved_and_listed_with_its_progress_laid_flat() {
        let store = BookmarkStore::new();
        let address = "https://example.com/a?utm_source=x";
        let page = "<title>Hi</title><p>Some text, long enough to be kept.</p>";
        let details = penta_bookmarks::extract(page, address);
        let article = penta_bookmarks::read_article(page, address);
        let saved = store
            .save(
                address,
                details,
                "",
                vec!["x"],
                Some(&article.markdown),
                vec![],
            )
            .unwrap();
        assert!(!saved.existing);
        assert_eq!(saved.bookmark.address, "https://example.com/a");
        let id = &saved.bookmark.id;
        assert_eq!(store.bookmarks().unwrap().len(), 1);
        assert_eq!(store.bookmarks().unwrap()[0].percent, None);
        let read = store.save_progress(id, 5).unwrap();
        assert_eq!((read.offset, read.percent.is_some()), (Some(5), true));
        assert!(!store.take_changes().is_empty());
    }

    #[test]
    fn a_highlight_is_kept_in_a_color_that_is_a_number() {
        let store = BookmarkStore::new();
        let address = "https://example.com/b";
        let page = "<p>Some text, long enough to be kept.</p>";
        let details = penta_bookmarks::extract(page, address);
        let article = penta_bookmarks::read_article(page, address);
        let id = store
            .save(
                address,
                details,
                "",
                vec![],
                Some(&article.markdown),
                vec![],
            )
            .unwrap()
            .bookmark
            .id;
        let h = store
            .add_highlight(&id, 0, 4, "Some", 0xFFEB3C, 1.0)
            .unwrap();
        assert_eq!((h.start, h.end, h.rgb), (0, 4, 0xFFEB3C));
        assert!(store.set_highlight_color(&id, &h.id, 0x1000000).is_err());
        assert_eq!(store.highlights(&id).unwrap().len(), 1);
    }

    #[test]
    fn the_store_is_shared_between_threads_by_the_generated_glue() {
        fn shared<T: Send + Sync + 'static>() {}
        shared::<BookmarkStore>();
    }
}

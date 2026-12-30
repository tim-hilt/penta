//! The Bookmarks store and the Article Text (`interface/bookmarks.bind`, ADR-0049). The logic
//! lives in `penta-bookmarks`; this holds what the interface adds: the flat Markup the Reader
//! shows and the errors as the bindings tell them.

use penta_base::markup::Rgb;
use penta_bookmarks::{
    Anchor, Bookmark, Bookmarks, Details, Highlight, Markup, PageComment, Place, Saved,
};
use std::collections::HashMap;
use std::sync::Arc;

/// Why the Bookmarks couldn't be read or saved.
#[derive(Debug)]
pub enum BookmarksError {
    Failed { message: String },
}

impl std::fmt::Display for BookmarksError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::Failed { message } = self;
        f.write_str(message)
    }
}

impl From<std::io::Error> for BookmarksError {
    fn from(e: std::io::Error) -> Self {
        Self::Failed {
            message: e.to_string(),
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

/// `strings` as the core takes them.
fn owned(strings: Vec<&str>) -> Vec<String> {
    strings.into_iter().map(str::to_owned).collect()
}

/// A link of the Article Text: UTF-16 offsets `start` up to `end` of its text, and where it leads.
pub struct ArticleLink {
    pub start: u64,
    pub end: u64,
    pub address: String,
}

/// A range of the Article, in UTF-16 offsets.
pub struct ArticleRange {
    pub start: u64,
    pub end: u64,
}

/// A passage of an Article marked in a color; its offsets are UTF-16, into the Article's Markdown.
pub struct ArticleHighlight {
    pub id: String,
    pub start: u64,
    pub end: u64,
    pub quoted_text: String,
    pub color: Rgb,
    pub created: u64,
    pub comment: Option<String>,
}

/// A Comment on a spot of an Article, `offset` being UTF-16, into its Markdown.
pub struct ArticleComment {
    pub id: String,
    pub offset: u64,
    pub created: u64,
    pub text: String,
}

/// Everything the user marked up on an Article, oldest first.
pub struct ArticleMarkup {
    pub highlights: Vec<ArticleHighlight>,
    pub page_comments: Vec<ArticleComment>,
}

impl From<Highlight> for ArticleHighlight {
    fn from(h: Highlight) -> Self {
        Self {
            id: h.id,
            start: h.anchor.start,
            end: h.anchor.end,
            quoted_text: h.quoted_text,
            color: h.color,
            created: h.created,
            comment: h.comment,
        }
    }
}

impl From<PageComment> for ArticleComment {
    fn from(c: PageComment) -> Self {
        Self {
            id: c.id,
            offset: c.place.offset,
            created: c.created,
            text: c.text,
        }
    }
}

impl From<Markup> for ArticleMarkup {
    fn from(m: Markup) -> Self {
        Self {
            highlights: m.highlights.into_iter().map(Into::into).collect(),
            page_comments: m.page_comments.into_iter().map(Into::into).collect(),
        }
    }
}

/// An Article as the Reader shows it. What the interface file says about it; each method is the
/// core's, in the shapes of the bindings.
pub struct ArticleText(penta_bookmarks::ArticleText);

impl ArticleText {
    pub fn new(article: &str) -> Self {
        Self(penta_bookmarks::ArticleText::new(article))
    }

    pub fn text(&self) -> String {
        self.0.text().to_owned()
    }

    pub fn links(&self) -> Vec<ArticleLink> {
        (self.0.links().iter())
            .map(|l| ArticleLink {
                start: l.start,
                end: l.end,
                address: l.address.clone(),
            })
            .collect()
    }

    pub fn text_offset(&self, article_offset: u64) -> u64 {
        self.0.text_offset(article_offset)
    }

    pub fn article_offset(&self, text_offset: u64) -> u64 {
        self.0.article_offset(text_offset)
    }

    pub fn article_range(&self, start: u64, end: u64) -> ArticleRange {
        let (start, end) = self.0.article_range(start, end);
        ArticleRange { start, end }
    }

    pub fn quote(&self, start: u64, end: u64) -> String {
        self.0.quote(start, end)
    }
}

/// The Bookmarks in a folder. What the interface file says about it; each method is the
/// core's, with the error as the bindings tell it.
pub struct BookmarkStore(pub(crate) Bookmarks);

impl BookmarkStore {
    pub fn open(root: &str) -> Result<Self, BookmarksError> {
        Ok(Self(Bookmarks::open(root)?))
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
        Ok(self
            .0
            .save(address, &details, title, &owned(tags), article, &images)?)
    }

    pub fn bookmarks(&self) -> Result<Vec<Bookmark>, BookmarksError> {
        Ok(self.0.list()?)
    }

    pub fn tags_in_use(&self) -> Result<Vec<String>, BookmarksError> {
        Ok(self.0.tags_in_use()?)
    }

    pub fn bookmarks_tagged(&self, tag: &str) -> Result<Vec<Bookmark>, BookmarksError> {
        Ok(self.0.list_tagged(tag)?)
    }

    pub fn read(&self, id: &str) -> Result<Bookmark, BookmarksError> {
        Ok(self.0.read(id)?)
    }

    pub fn read_cover(&self, id: &str) -> Result<Vec<u8>, BookmarksError> {
        Ok(self.0.read_cover(id)?)
    }

    pub fn read_article(&self, id: &str) -> Result<String, BookmarksError> {
        Ok(self.0.read_article(id)?)
    }

    pub fn read_image(&self, id: &str, name: &str) -> Result<Vec<u8>, BookmarksError> {
        Ok(self.0.read_image(id, name)?)
    }

    pub fn rename(&self, id: &str, title: &str) -> Result<Bookmark, BookmarksError> {
        Ok(self.0.rename(id, title)?)
    }

    pub fn set_tags(&self, id: &str, tags: Vec<&str>) -> Result<Bookmark, BookmarksError> {
        Ok(self.0.set_tags(id, &owned(tags))?)
    }

    pub fn remove_tag_everywhere(&self, tag: &str) -> Result<(), BookmarksError> {
        Ok(self.0.remove_tag_everywhere(tag)?)
    }

    pub fn save_progress(&self, id: &str, offset: u64) -> Result<Bookmark, BookmarksError> {
        Ok(self.0.save_progress(id, offset)?)
    }

    pub fn markup(&self, id: &str) -> Result<ArticleMarkup, BookmarksError> {
        Ok(self.0.markup(id)?.into())
    }

    pub fn add_highlight(
        &self,
        id: &str,
        start: u64,
        end: u64,
        quoted_text: &str,
        color: Rgb,
        created: u64,
    ) -> Result<ArticleHighlight, BookmarksError> {
        let anchor = Anchor { start, end };
        Ok(self
            .0
            .add_highlight(id, anchor, quoted_text, color, created)?
            .into())
    }

    pub fn set_highlight_color(
        &self,
        id: &str,
        highlight: &str,
        color: Rgb,
    ) -> Result<(), BookmarksError> {
        Ok(self.0.set_highlight_color(id, highlight, color)?)
    }

    pub fn set_highlight_comment(
        &self,
        id: &str,
        highlight: &str,
        comment: &str,
    ) -> Result<(), BookmarksError> {
        Ok(self.0.set_highlight_comment(id, highlight, comment)?)
    }

    pub fn remove_highlight(&self, id: &str, highlight: &str) -> Result<(), BookmarksError> {
        Ok(self.0.remove_highlight(id, highlight)?)
    }

    pub fn add_page_comment(
        &self,
        id: &str,
        offset: u64,
        created: u64,
    ) -> Result<ArticleComment, BookmarksError> {
        Ok(self
            .0
            .add_page_comment(id, Place { offset }, created)?
            .into())
    }

    pub fn set_page_comment_text(
        &self,
        id: &str,
        comment: &str,
        text: &str,
    ) -> Result<(), BookmarksError> {
        Ok(self.0.set_page_comment_text(id, comment, text)?)
    }

    pub fn remove_page_comment(&self, id: &str, comment: &str) -> Result<(), BookmarksError> {
        Ok(self.0.remove_page_comment(id, comment)?)
    }

    pub fn add_article(
        &self,
        id: &str,
        article: &str,
        images: Vec<DownloadedImage>,
    ) -> Result<Bookmark, BookmarksError> {
        Ok(self.0.add_article(id, article, &by_address(images))?)
    }

    pub fn drop_article(&self, id: &str) -> Result<Bookmark, BookmarksError> {
        Ok(self.0.drop_article(id)?)
    }

    pub fn take_from(&self, other: Arc<BookmarkStore>) -> Result<u64, BookmarksError> {
        Ok(self.0.take_from(&other.0)? as u64)
    }

    pub fn delete(&self, id: &str) -> Result<(), BookmarksError> {
        Ok(self.0.delete(id)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_saved_through_the_bindings_is_listed() {
        let dir =
            std::env::temp_dir().join(format!("penta-bindings-bookmarks-{}", std::process::id()));
        let store = BookmarkStore::open(&dir.join("Bookmarks").to_string_lossy()).unwrap();
        let address = "https://example.com/a?utm_source=x";
        let details = penta_bookmarks::extract("<title>Hi</title>", address);
        let page = "<p>Some text, long enough to be kept.</p>";
        let article = penta_bookmarks::read_article(page, address);
        let saved = store
            .save(
                address,
                details,
                "",
                vec!["read"],
                Some(&article.markdown),
                vec![],
            )
            .unwrap();
        let rows = store.bookmarks().unwrap();
        assert_eq!(
            (
                rows[0].title.as_str(),
                rows[0].address.as_str(),
                &rows[0].tags[..],
                saved.existing
            ),
            (
                "Hi",
                "https://example.com/a",
                &["read".to_owned()][..],
                false
            )
        );
        assert_eq!(
            store.read_article(&rows[0].id).unwrap(),
            "Some text, long enough to be kept.\n"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}

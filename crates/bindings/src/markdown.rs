//! The Markdown surface of the UniFFI library (ADR-0007). The logic lives in
//! `penta_base::markdown`.

use penta_base::markdown::{
    Block, BlockSpan, Description, Inline, InlineSpan, Ligature, LinkSpan, TextEdit, TextRange,
    Title,
};
use penta_search::Needle;

/// What an inline span is formatted as.
#[uniffi::remote(Enum)]
pub enum Inline {
    Emphasis,
    Strong,
    Code,
}

/// A formatted span at `start..end` (UTF-16 code units), whose first and last
/// `marker_len` units are its markers.
#[uniffi::remote(Record)]
pub struct InlineSpan {
    pub kind: Inline,
    pub start: u32,
    pub end: u32,
    pub marker_len: u32,
}

/// What a block of a Description is.
#[uniffi::remote(Enum)]
pub enum Block {
    Paragraph,
    Heading,
    Bullet,
    Numbered,
    Quote,
    CodeFence,
    Image,
    Video,
}

/// A block at `start..end` with its marker at `marker_start..marker_end`; a
/// fence's closing marker is `closing_start..closing_end`.
#[uniffi::remote(Record)]
pub struct BlockSpan {
    pub kind: Block,
    pub start: u32,
    pub end: u32,
    pub marker_start: u32,
    pub marker_end: u32,
    pub level: u32,
    pub number: u32,
    pub target: String,
    pub closing_start: u32,
    pub closing_end: u32,
}

/// A link `[text](target)`; its markers are `start..text_start` and `text_end..end`.
#[uniffi::remote(Record)]
pub struct LinkSpan {
    pub start: u32,
    pub end: u32,
    pub text_start: u32,
    pub text_end: u32,
    pub target: String,
}

/// A parsed Title: its Inline formatting (outer spans first) and links.
#[uniffi::remote(Record)]
pub struct Title {
    pub inlines: Vec<InlineSpan>,
    pub links: Vec<LinkSpan>,
}

/// The Inline formatting and links of a Title.
#[uniffi::export]
pub fn parse_title(text: String) -> Title {
    penta_base::markdown::parse_title(&text)
}

/// A parsed Description.
#[uniffi::remote(Record)]
pub struct Description {
    pub blocks: Vec<BlockSpan>,
    pub inlines: Vec<InlineSpan>,
    pub links: Vec<LinkSpan>,
}

/// A range in UTF-16 code units.
#[uniffi::remote(Record)]
pub struct TextRange {
    pub start: u32,
    pub end: u32,
}

/// Where Search first finds `query` in `text` (ignoring case and accents), in UTF-16 units of
/// `text` as written; `None` if it is not there or blank. Where a Note opens when found by its Body.
#[uniffi::export]
pub fn first_match(text: String, query: String) -> Option<TextRange> {
    let range = Needle::new(&query)?.find_all(&text).into_iter().next()?;
    Some(TextRange {
        start: range.start as u32,
        end: range.end as u32,
    })
}

/// The blocks, Inline formatting and links of a Description.
#[uniffi::export]
pub fn parse_description(text: String) -> Description {
    penta_base::markdown::parse_description(&text)
}

/// What a caret (UTF-16 offset) shows raw: its line, or the whole fence it is in.
#[uniffi::export]
pub fn raw_range(text: String, caret: u32) -> TextRange {
    penta_base::markdown::raw_range(&text, caret)
}

/// A change to a text: `start..end` (UTF-16 code units) is replaced by
/// `replacement`, and the selection is `selection_start..selection_end` of the
/// text after the change.
#[uniffi::remote(Record)]
pub struct TextEdit {
    pub start: u32,
    pub end: u32,
    pub replacement: String,
    pub selection_start: u32,
    pub selection_end: u32,
}

/// The edit for Return with the selection `start..end`: continues or ends a
/// list item, else a plain line break.
#[uniffi::export]
pub fn return_at(text: String, start: u32, end: u32) -> TextEdit {
    penta_base::markdown::return_at(&text, start, end)
}

/// The edit that indents or outdents the list items touched by the selection
/// by two spaces; `None` when nothing changes.
#[uniffi::export]
pub fn shift_items(text: String, start: u32, end: u32, outdent: bool) -> Option<TextEdit> {
    penta_base::markdown::shift_items(&text, start, end, outdent)
}

/// The edit for ⌘B, ⌘I or ⌘E with the selection `start..end`: removes the
/// `kind` markers around or in the selection, else wraps it in them.
#[uniffi::export]
pub fn toggle_inline(text: String, start: u32, end: u32, kind: Inline) -> TextEdit {
    penta_base::markdown::toggle_inline(&text, start, end, kind)
}

/// The edit for pasting `pasted` over the selection `start..end`: the selection
/// as a link to the address when the clipboard is exactly one; `None` for an
/// ordinary paste.
#[uniffi::export]
pub fn paste_link(text: String, start: u32, end: u32, pasted: String) -> Option<TextEdit> {
    penta_base::markdown::paste_link(&text, start, end, &pasted)
}

/// The line a Task row shows for a Description; format it like a Title.
#[uniffi::export]
pub fn row_preview(text: String) -> String {
    penta_base::markdown::row_preview(&text)
}

/// The references of the Attachments a text shows, in text order.
#[uniffi::export]
pub fn attachment_targets(text: String) -> Vec<String> {
    penta_base::markdown::attachment_targets(&text)
}

/// The edit that puts the Attachment `reference` on a line of its own, replacing
/// the selection `start..end`.
#[uniffi::export]
pub fn insert_attachment(text: String, start: u32, end: u32, reference: String) -> TextEdit {
    penta_base::markdown::insert_attachment(&text, start, end, &reference)
}

/// A character sequence to draw as one glyph, `start..end` in UTF-16 code units.
#[uniffi::remote(Record)]
pub struct Ligature {
    pub start: u32,
    pub end: u32,
    pub glyph: String,
}

/// The sequences of a Title or Description to draw as one glyph, in text order.
#[uniffi::export]
pub fn ligatures(text: String) -> Vec<Ligature> {
    penta_base::markdown::ligatures(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_match_ignores_case_and_accents_and_counts_utf16_units() {
        let found = first_match("😀 a Café, a CAFE".into(), "cafe".into()).unwrap();
        assert_eq!((found.start, found.end), (5, 9));
        assert!(first_match("tea".into(), "coffee".into()).is_none());
        assert!(first_match("tea".into(), "  ".into()).is_none());
    }
}

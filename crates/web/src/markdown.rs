//! The Markdown surface of the wasm exports, mirroring
//! `crates/bindings/src/markdown.rs`.

use wasm_bindgen::prelude::*;

mirror_enum!(
    /// What an inline span is formatted as.
    Inline in penta_base::markdown::Inline { Emphasis, Strong, Code }
);

record!(
    /// A formatted span at `start..end` (UTF-16 code units), whose first and last
    /// `markerLen` units are its markers.
    #[derive(Clone)]
    pub struct InlineSpan {
        pub kind: Inline,
        pub start: u32,
        pub end: u32,
        #[wasm_bindgen(js_name = markerLen)]
        pub marker_len: u32,
    }
);

impl From<penta_base::markdown::InlineSpan> for InlineSpan {
    fn from(s: penta_base::markdown::InlineSpan) -> Self {
        Self {
            kind: s.kind.into(),
            start: s.start,
            end: s.end,
            marker_len: s.marker_len,
        }
    }
}

mirror_enum!(
    /// What a block of a Description is.
    Block in penta_base::markdown::Block {
        Paragraph, Heading, Bullet, Numbered, Quote, CodeFence, Image, Video
    }
);

record!(
    /// A block at `start..end` with its marker at `markerStart..markerEnd`; a
    /// fence's closing marker is `closingStart..closingEnd`.
    #[derive(Clone)]
    pub struct BlockSpan {
        pub kind: Block,
        pub start: u32,
        pub end: u32,
        #[wasm_bindgen(js_name = markerStart)]
        pub marker_start: u32,
        #[wasm_bindgen(js_name = markerEnd)]
        pub marker_end: u32,
        pub level: u32,
        pub number: u32,
        /// An Image's reference.
        pub target: String,
        #[wasm_bindgen(js_name = closingStart)]
        pub closing_start: u32,
        #[wasm_bindgen(js_name = closingEnd)]
        pub closing_end: u32,
    }
);

record!(
    /// A link `[text](target)`; its markers are `start..textStart` and `textEnd..end`.
    #[derive(Clone)]
    pub struct LinkSpan {
        pub start: u32,
        pub end: u32,
        #[wasm_bindgen(js_name = textStart)]
        pub text_start: u32,
        #[wasm_bindgen(js_name = textEnd)]
        pub text_end: u32,
        pub target: String,
    }
);

impl From<penta_base::markdown::LinkSpan> for LinkSpan {
    fn from(l: penta_base::markdown::LinkSpan) -> Self {
        Self {
            start: l.start,
            end: l.end,
            text_start: l.text_start,
            text_end: l.text_end,
            target: l.target,
        }
    }
}

record!(
    /// A parsed Title: its Inline formatting (outer spans first) and links.
    pub struct Title {
        pub inlines: Vec<InlineSpan>,
        pub links: Vec<LinkSpan>,
    }
);

/// The Inline formatting and links of a Title.
#[wasm_bindgen(js_name = parseTitle)]
pub fn parse_title(text: &str) -> Title {
    let t = penta_base::markdown::parse_title(text);
    Title {
        inlines: t.inlines.into_iter().map(Into::into).collect(),
        links: t.links.into_iter().map(Into::into).collect(),
    }
}

record!(
    /// A parsed Description.
    pub struct Description {
        pub blocks: Vec<BlockSpan>,
        pub inlines: Vec<InlineSpan>,
        pub links: Vec<LinkSpan>,
    }
);

/// The blocks, Inline formatting and links of a Description.
#[wasm_bindgen(js_name = parseDescription)]
pub fn parse_description(text: &str) -> Description {
    let d = penta_base::markdown::parse_description(text);
    Description {
        blocks: d
            .blocks
            .into_iter()
            .map(|b| BlockSpan {
                kind: b.kind.into(),
                start: b.start,
                end: b.end,
                marker_start: b.marker_start,
                marker_end: b.marker_end,
                level: b.level,
                number: b.number,
                target: b.target,
                closing_start: b.closing_start,
                closing_end: b.closing_end,
            })
            .collect(),
        inlines: d.inlines.into_iter().map(Into::into).collect(),
        links: d.links.into_iter().map(Into::into).collect(),
    }
}

record!(
    /// A range in UTF-16 code units.
    pub struct TextRange {
        pub start: u32,
        pub end: u32,
    }
);

/// What a caret (UTF-16 offset) shows raw: its line, or the whole fence it is in.
#[wasm_bindgen(js_name = rawRange)]
pub fn raw_range(text: &str, caret: u32) -> TextRange {
    let r = penta_base::markdown::raw_range(text, caret);
    TextRange {
        start: r.start,
        end: r.end,
    }
}

record!(
    /// A change to a text: `start..end` (UTF-16 code units) is replaced by
    /// `replacement`, and the selection is `selectionStart..selectionEnd` of the
    /// text after the change.
    pub struct TextEdit {
        pub start: u32,
        pub end: u32,
        pub replacement: String,
        #[wasm_bindgen(js_name = selectionStart)]
        pub selection_start: u32,
        #[wasm_bindgen(js_name = selectionEnd)]
        pub selection_end: u32,
    }
);

impl From<penta_base::markdown::TextEdit> for TextEdit {
    fn from(e: penta_base::markdown::TextEdit) -> Self {
        Self {
            start: e.start,
            end: e.end,
            replacement: e.replacement,
            selection_start: e.selection_start,
            selection_end: e.selection_end,
        }
    }
}

/// The edit for Return with the selection `start..end`: continues or ends a
/// list item, else a plain line break.
#[wasm_bindgen(js_name = returnAt)]
pub fn return_at(text: &str, start: u32, end: u32) -> TextEdit {
    penta_base::markdown::return_at(text, start, end).into()
}

/// The edit that indents or outdents the list items touched by the selection
/// by two spaces; `undefined` when nothing changes.
#[wasm_bindgen(js_name = shiftItems)]
pub fn shift_items(text: &str, start: u32, end: u32, outdent: bool) -> Option<TextEdit> {
    penta_base::markdown::shift_items(text, start, end, outdent).map(Into::into)
}

/// The edit for ⌘B, ⌘I or ⌘E with the selection `start..end`: removes the
/// `kind` markers around or in the selection, else wraps it in them.
#[wasm_bindgen(js_name = toggleInline)]
pub fn toggle_inline(text: &str, start: u32, end: u32, kind: Inline) -> TextEdit {
    penta_base::markdown::toggle_inline(text, start, end, kind.into()).into()
}

/// The edit for pasting `pasted` over the selection `start..end`: the selection
/// as a link to the address when the clipboard is exactly one; `undefined` for an
/// ordinary paste.
#[wasm_bindgen(js_name = pasteLink)]
pub fn paste_link(text: &str, start: u32, end: u32, pasted: &str) -> Option<TextEdit> {
    penta_base::markdown::paste_link(text, start, end, pasted).map(Into::into)
}

/// The line a Task row shows for a Description; format it like a Title.
#[wasm_bindgen(js_name = rowPreview)]
pub fn row_preview(text: &str) -> String {
    penta_base::markdown::row_preview(text)
}

/// A Title as plain text: each link replaced by its text.
#[wasm_bindgen(js_name = titleText)]
pub fn title_text(text: &str) -> String {
    penta_base::markdown::title_text(text)
}

/// The references of the Attachments a text shows, in text order.
#[wasm_bindgen(js_name = attachmentTargets)]
pub fn attachment_targets(text: &str) -> Vec<String> {
    penta_base::markdown::attachment_targets(text)
}

/// The edit that puts the Attachment `reference` on a line of its own, replacing
/// the selection `start..end`.
#[wasm_bindgen(js_name = insertAttachment)]
pub fn insert_attachment(text: &str, start: u32, end: u32, reference: &str) -> TextEdit {
    penta_base::markdown::insert_attachment(text, start, end, reference).into()
}

record!(
    /// A character sequence to draw as one glyph, `start..end` in UTF-16 code units.
    #[derive(Clone)]
    pub struct Ligature {
        pub start: u32,
        pub end: u32,
        pub glyph: String,
    }
);

/// The sequences of a Title or Description to draw as one glyph, in text order.
#[wasm_bindgen]
pub fn ligatures(text: &str) -> Vec<Ligature> {
    penta_base::markdown::ligatures(text)
        .into_iter()
        .map(|l| Ligature {
            start: l.start,
            end: l.end,
            glyph: l.glyph,
        })
        .collect()
}

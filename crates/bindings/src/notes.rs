//! The Notes surface of the UniFFI library (ADR-0007): the Notes store. The
//! logic lives in `penta-notes`.

use penta_base::markdown::TextRange;
use penta_notes::{Note, Notes, Row};
use penta_search::Needle;
use std::path::Path;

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

/// Why the Notes couldn't be read or saved.
#[derive(Debug, uniffi::Error)]
#[uniffi(flat_error)]
pub enum NotesError {
    Failed(String),
}

impl std::fmt::Display for NotesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::Failed(message) = self;
        f.write_str(message)
    }
}

impl From<std::io::Error> for NotesError {
    fn from(e: std::io::Error) -> Self {
        Self::Failed(e.to_string())
    }
}

/// A Note's Title and Body as typed, see `penta_notes::Note`.
#[uniffi::remote(Record)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub body: String,
    /// In the order they were added.
    pub tags: Vec<String>,
}

/// A Note as one row of the list, see `penta_notes::Row` (named apart from
/// the Tasks' rows).
#[derive(uniffi::Record)]
pub struct ListedNote {
    pub id: String,
    pub title: String,
    /// The Body's line to show when the Title is empty; format it like a Title.
    pub preview: String,
    /// UTC ISO 8601.
    pub updated: String,
    pub tags: Vec<String>,
}

impl From<Row> for ListedNote {
    fn from(row: Row) -> Self {
        Self {
            id: row.id,
            title: row.title,
            preview: row.preview,
            updated: row.updated,
            tags: row.tags,
        }
    }
}

/// The Notes in a folder, see `penta_notes::Notes`.
#[derive(uniffi::Object)]
pub struct NoteStore(pub(crate) Notes);

#[uniffi::export]
impl NoteStore {
    /// Opens the Notes in the folder `root`, creating it if needed.
    #[uniffi::constructor]
    pub fn open(root: String) -> Result<Self, NotesError> {
        Ok(Self(Notes::open(root)?))
    }

    /// Saves a new Note, empty but for the valid `tags` to start with.
    pub fn create(&self, tags: Vec<String>) -> Result<Note, NotesError> {
        Ok(self.0.create(&tags)?)
    }

    pub fn read(&self, id: String) -> Result<Note, NotesError> {
        Ok(self.0.read(&id)?)
    }

    /// Sets the Title and Body as typed and bumps `updated`.
    pub fn edit(&self, id: String, title: String, body: String) -> Result<Note, NotesError> {
        Ok(self.0.edit(&id, &title, &body)?)
    }

    /// Sets the Note's Tags to exactly these, in one write; refuses an invalid
    /// Tag, saving nothing. New Tags join the Tags file.
    pub fn set_tags(&self, id: String, tags: Vec<String>) -> Result<Note, NotesError> {
        Ok(self.0.set_tags(&id, &tags)?)
    }

    /// Takes the Tag off every Note, for Delete a Tag.
    pub fn remove_tag_everywhere(&self, tag: String) -> Result<(), NotesError> {
        Ok(self.0.remove_tag_everywhere(&tag)?)
    }

    pub fn delete(&self, id: String) -> Result<(), NotesError> {
        Ok(self.0.delete(&id)?)
    }

    /// Keeps `bytes`, a PNG, JPEG, GIF, WebP, MP4 or MOV, beside the Note; the reference for its Body.
    pub fn add_attachment(&self, id: String, bytes: Vec<u8>) -> Result<String, NotesError> {
        Ok(self.0.add_attachment(&id, &bytes)?)
    }

    /// Like `add_attachment`, for the file at `path`: copied, never read into memory (a long
    /// Video).
    pub fn add_attachment_file(&self, id: String, path: String) -> Result<String, NotesError> {
        Ok(self.0.add_attachment_file(&id, Path::new(&path))?)
    }

    /// Where the Attachment `reference` names is, to play it as a file; `None` if it
    /// isn't on this Device.
    pub fn attachment_file(&self, reference: String) -> Option<String> {
        let path = self.0.attachment_file(&reference)?;
        Some(path.to_string_lossy().into_owned())
    }

    /// The bytes of the Attachment `reference` names beside the Note.
    pub fn read_attachment(&self, id: String, reference: String) -> Result<Vec<u8>, NotesError> {
        Ok(self.0.read_attachment(&id, &reference)?)
    }

    /// Deletes those of the `references` beside the Note that no Note shows any more; for leaving it.
    pub fn release_attachments(
        &self,
        id: String,
        references: Vec<String>,
    ) -> Result<(), NotesError> {
        Ok(self.0.release_attachments(&id, &references)?)
    }

    /// Deletes the Note if its Title and Body are empty; for leaving it.
    pub fn discard_if_empty(&self, id: String) -> Result<(), NotesError> {
        Ok(self.0.discard_if_empty(&id)?)
    }

    /// Every Note, newest `updated` first.
    pub fn notes(&self) -> Result<Vec<ListedNote>, NotesError> {
        Ok(self.0.list()?.into_iter().map(Into::into).collect())
    }

    /// The Notes carrying exactly the Tag, newest `updated` first.
    pub fn notes_tagged(&self, tag: String) -> Result<Vec<ListedNote>, NotesError> {
        Ok(self
            .0
            .list_tagged(&tag)?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// The Tags some Note carries, by Relevance.
    pub fn tags_in_use(&self) -> Result<Vec<String>, NotesError> {
        Ok(self.0.tags_in_use()?)
    }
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

    #[test]
    fn a_note_written_through_the_bindings_is_listed() {
        let dir = std::env::temp_dir().join(format!("penta-bindings-notes-{}", std::process::id()));
        let store = NoteStore::open(dir.join("Notes").to_string_lossy().into_owned()).unwrap();
        let note = store.create(vec!["work".into()]).unwrap();
        store
            .set_tags(note.id.clone(), vec!["work".into(), "home".into()])
            .unwrap();
        store
            .edit(note.id.clone(), "Title".into(), "- first\n".into())
            .unwrap();
        let rows = store.notes().unwrap();
        assert_eq!(
            (rows[0].title.as_str(), rows[0].preview.as_str()),
            ("Title", "first")
        );
        assert_eq!(rows[0].tags, ["work", "home"]);
        assert_eq!(store.read(note.id.clone()).unwrap().tags, ["work", "home"]);
        let work = store.notes_tagged("work".into()).unwrap();
        assert_eq!(work.len(), 1);
        assert!(store.notes_tagged("play".into()).unwrap().is_empty());
        assert_eq!(store.tags_in_use().unwrap(), ["home", "work"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

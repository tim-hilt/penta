//! The Notes store (`interface/notes.bind`, ADR-0049). The logic lives in
//! `penta-notes`.

use penta_notes::{Note, Notes, Row};
use std::path::Path;

/// Why the Notes couldn't be read or saved.
#[derive(Debug)]
pub enum NotesError {
    Failed { message: String },
}

impl std::fmt::Display for NotesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::Failed { message } = self;
        f.write_str(message)
    }
}

impl From<std::io::Error> for NotesError {
    fn from(e: std::io::Error) -> Self {
        Self::Failed {
            message: e.to_string(),
        }
    }
}

/// `strings` as the core takes them.
fn owned(strings: Vec<&str>) -> Vec<String> {
    strings.into_iter().map(str::to_owned).collect()
}

/// The Notes in a folder. What the interface file says about it; each method
/// is the core's, with the error as the bindings tell it.
pub struct NoteStore(pub(crate) Notes);

impl NoteStore {
    pub fn open(root: &str) -> Result<Self, NotesError> {
        Ok(Self(Notes::open(root)?))
    }

    pub fn create(&self, tags: Vec<&str>) -> Result<Note, NotesError> {
        Ok(self.0.create(&owned(tags))?)
    }

    pub fn read(&self, id: &str) -> Result<Note, NotesError> {
        Ok(self.0.read(id)?)
    }

    pub fn edit(&self, id: &str, title: &str, body: &str) -> Result<Note, NotesError> {
        Ok(self.0.edit(id, title, body)?)
    }

    pub fn set_tags(&self, id: &str, tags: Vec<&str>) -> Result<Note, NotesError> {
        Ok(self.0.set_tags(id, &owned(tags))?)
    }

    pub fn remove_tag_everywhere(&self, tag: &str) -> Result<(), NotesError> {
        Ok(self.0.remove_tag_everywhere(tag)?)
    }

    pub fn delete(&self, id: &str) -> Result<(), NotesError> {
        Ok(self.0.delete(id)?)
    }

    pub fn add_attachment(&self, id: &str, bytes: &[u8]) -> Result<String, NotesError> {
        Ok(self.0.add_attachment(id, bytes)?)
    }

    pub fn add_attachment_file(&self, id: &str, path: &str) -> Result<String, NotesError> {
        Ok(self.0.add_attachment_file(id, Path::new(path))?)
    }

    pub fn attachment_file(&self, reference: &str) -> Option<String> {
        let path = self.0.attachment_file(reference)?;
        Some(path.to_string_lossy().into_owned())
    }

    pub fn read_attachment(&self, id: &str, reference: &str) -> Result<Vec<u8>, NotesError> {
        Ok(self.0.read_attachment(id, reference)?)
    }

    pub fn release_attachments(&self, id: &str, references: Vec<&str>) -> Result<(), NotesError> {
        Ok(self.0.release_attachments(id, &owned(references))?)
    }

    pub fn discard_if_empty(&self, id: &str) -> Result<(), NotesError> {
        Ok(self.0.discard_if_empty(id)?)
    }

    pub fn notes(&self) -> Result<Vec<Row>, NotesError> {
        Ok(self.0.list()?)
    }

    pub fn notes_tagged(&self, tag: &str) -> Result<Vec<Row>, NotesError> {
        Ok(self.0.list_tagged(tag)?)
    }

    pub fn tags_in_use(&self) -> Result<Vec<String>, NotesError> {
        Ok(self.0.tags_in_use()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_written_through_the_bindings_is_listed() {
        let dir = std::env::temp_dir().join(format!("penta-bindings-notes-{}", std::process::id()));
        let store = NoteStore::open(&dir.join("Notes").to_string_lossy()).unwrap();
        let note = store.create(vec!["work"]).unwrap();
        store.set_tags(&note.id, vec!["work", "home"]).unwrap();
        store.edit(&note.id, "Title", "- first\n").unwrap();
        let rows = store.notes().unwrap();
        assert_eq!(
            (rows[0].title.as_str(), rows[0].preview.as_str()),
            ("Title", "first")
        );
        assert_eq!(rows[0].tags, ["work", "home"]);
        assert_eq!(store.read(&note.id).unwrap().tags, ["work", "home"]);
        let work = store.notes_tagged("work").unwrap();
        assert_eq!(work.len(), 1);
        assert!(store.notes_tagged("play").unwrap().is_empty());
        assert_eq!(store.tags_in_use().unwrap(), ["home", "work"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

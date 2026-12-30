//! The Notes surface of the wasm exports (`interface/notes.bind`), mirroring
//! `crates/bindings/src/notes.rs`.
//!
//! The store works on files in memory as the Tasks' does: the client hands in
//! the files it has saved when opening, and after each change saves the files
//! `take_changes` names.

use penta_notes::{Files, MemoryFiles, Notes};
use std::path::Path;
use std::sync::Arc;

/// Why the Notes couldn't be read or saved: the message of the I/O error.
#[derive(Debug)]
pub struct NotesError(String);

impl std::fmt::Display for NotesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<std::io::Error> for NotesError {
    fn from(e: std::io::Error) -> Self {
        Self(e.to_string())
    }
}

/// The folder the Notes are kept in, in the app's storage.
pub fn folder() -> String {
    Notes::FOLDER.to_owned()
}

/// The files to load, by their paths in the app's storage, `*` standing for any name.
pub fn text_files() -> Vec<String> {
    Notes::text_files()
}

/// `strings` as the core takes them.
fn owned(strings: Vec<&str>) -> Vec<String> {
    strings.into_iter().map(str::to_owned).collect()
}

/// The Notes, see `penta_notes::Notes`. What the interface file says about it; each method is
/// the core's, with the error as the bindings tell it.
pub struct NoteStore {
    files: Arc<MemoryFiles>,
    pub(crate) notes: Notes,
}

impl NoteStore {
    pub fn new() -> Self {
        let files = Arc::new(MemoryFiles::default());
        let notes = Notes::open_in(files.clone(), Notes::FOLDER);
        Self { files, notes }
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

    pub fn create(&self, tags: Vec<&str>) -> Result<penta_notes::Note, NotesError> {
        Ok(self.notes.create(&owned(tags))?)
    }

    pub fn read(&self, id: &str) -> Result<penta_notes::Note, NotesError> {
        Ok(self.notes.read(id)?)
    }

    pub fn edit(&self, id: &str, title: &str, body: &str) -> Result<penta_notes::Note, NotesError> {
        Ok(self.notes.edit(id, title, body)?)
    }

    pub fn delete(&self, id: &str) -> Result<(), NotesError> {
        Ok(self.notes.delete(id)?)
    }

    pub fn set_tags(&self, id: &str, tags: Vec<&str>) -> Result<penta_notes::Note, NotesError> {
        Ok(self.notes.set_tags(id, &owned(tags))?)
    }

    pub fn remove_tag_everywhere(&self, tag: &str) -> Result<(), NotesError> {
        Ok(self.notes.remove_tag_everywhere(tag)?)
    }

    pub fn add_attachment(&self, id: &str, bytes: &[u8]) -> Result<String, NotesError> {
        Ok(self.notes.add_attachment(id, bytes)?)
    }

    pub fn release_attachments(&self, id: &str, references: Vec<&str>) -> Result<(), NotesError> {
        Ok(self.notes.release_attachments(id, &owned(references))?)
    }

    pub fn discard_if_empty(&self, id: &str) -> Result<(), NotesError> {
        Ok(self.notes.discard_if_empty(id)?)
    }

    pub fn notes(&self) -> Result<Vec<penta_notes::Row>, NotesError> {
        Ok(self.notes.list()?)
    }

    pub fn notes_tagged(&self, tag: &str) -> Result<Vec<penta_notes::Row>, NotesError> {
        Ok(self.notes.list_tagged(tag)?)
    }

    pub fn tags_in_use(&self) -> Result<Vec<String>, NotesError> {
        Ok(self.notes.tags_in_use()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_is_kept_in_files_that_the_client_saves() {
        let store = NoteStore::new();
        let note = store.create(vec![]).unwrap();
        let note = store.edit(&note.id, "Title", "Body").unwrap();
        let changes = store.take_changes();
        let path = changes.iter().find(|p| p.contains(&note.id)).unwrap();
        let bytes = store.file_bytes(path).unwrap();
        assert!(String::from_utf8(bytes).unwrap().contains("Body"));
        assert!(store.take_changes().is_empty());
        assert_eq!(store.notes().unwrap().len(), 1);
    }

    #[test]
    fn files_that_were_saved_are_loaded_without_being_changes() {
        let store = NoteStore::new();
        let note = store.create(vec![]).unwrap();
        store.edit(&note.id, "Kept", "").unwrap();
        let saved: Vec<(String, Vec<u8>)> = (store.take_changes().into_iter())
            .filter_map(|p| Some((p.clone(), store.file_bytes(&p)?)))
            .collect();
        let reopened = NoteStore::new();
        for (path, bytes) in &saved {
            reopened.load_file(path, std::str::from_utf8(bytes).unwrap());
        }
        assert!(reopened.take_changes().is_empty());
        assert_eq!(reopened.read(&note.id).unwrap().title, "Kept");
    }

    #[test]
    fn an_error_is_the_message_of_the_failure() {
        let store = NoteStore::new();
        assert!(!store.read("missing").unwrap_err().to_string().is_empty());
    }

    #[test]
    fn the_store_is_shared_between_threads_by_the_generated_glue() {
        fn shared<T: Send + Sync + 'static>() {}
        shared::<NoteStore>();
    }
}

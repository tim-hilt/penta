//! Attachments (ADR-0029, ADR-0035): `<id>.<ext>` beside the Notes that show them,
//! referenced from a Body as `![](<id>.<ext>)`. A reference means the Attachment
//! beside the Note, so any Notes can share one.

use super::Notes;
use penta_base::attachments::{extension, file_extension, is_attachment_file, new_reference};
use penta_base::markdown::attachment_targets;
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

impl Notes {
    /// Keeps `bytes`, a PNG, JPEG, GIF, WebP, MP4 or MOV, as they are beside the Note
    /// `id`; the reference to write into its Body. `InvalidData` for any other
    /// format, `NotFound` if there is no such Note.
    pub fn add_attachment(&self, id: &str, bytes: &[u8]) -> io::Result<String> {
        let extension = extension(bytes).ok_or(io::ErrorKind::InvalidData)?;
        self.find(id)?;
        let reference = new_reference(extension);
        self.files.write_bytes(&self.root.join(&reference), bytes)?;
        Ok(reference)
    }

    /// Like `add_attachment`, for the file at `source`: copied, never read into
    /// memory (a long Video).
    pub fn add_attachment_file(&self, id: &str, source: &Path) -> io::Result<String> {
        let extension = file_extension(source)?.ok_or(io::ErrorKind::InvalidData)?;
        self.find(id)?;
        let reference = new_reference(extension);
        self.files.copy_from(source, &self.root.join(&reference))?;
        Ok(reference)
    }

    /// The bytes of the Attachment `reference` names beside the Note `id`;
    /// `NotFound` if there is none, or if `reference` isn't one (so it can't
    /// reach other files).
    pub fn read_attachment(&self, id: &str, reference: &str) -> io::Result<Vec<u8>> {
        self.find(id)?;
        let path = self
            .attachment_path(reference)
            .ok_or(io::ErrorKind::NotFound)?;
        self.files.read_bytes(&path)
    }

    /// Where the Attachment `reference` names is, to read it as a file (to play a
    /// Video); `None` if it isn't on this Device, or if `reference` isn't one.
    pub fn attachment_file(&self, reference: &str) -> Option<PathBuf> {
        self.attachment_path(reference)
            .filter(|path| self.files.exists(path))
    }

    /// Deletes those of the Attachments `references` beside the Note `id` that no
    /// Note there shows any more; others, and anything that isn't an Attachment,
    /// stay. For a client leaving the Note, with the Attachments it showed or added
    /// meanwhile (never a sweep of every unreferenced Attachment, since an Attachment
    /// can Sync before the Note that shows it).
    pub fn release_attachments(&self, id: &str, references: &[String]) -> io::Result<()> {
        if references.is_empty() {
            return Ok(()); // without reading every Note
        }
        self.find(id)?;
        self.release_unshown(references)
    }

    /// Releases `references` (see `release_attachments`).
    pub(super) fn release_unshown(&self, references: &[String]) -> io::Result<()> {
        let shown = self.shown()?;
        for reference in references.iter().filter(|r| !shown.contains(*r)) {
            let Some(path) = self.attachment_path(reference) else {
                continue;
            };
            match self.files.remove(&path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        Ok(())
    }

    fn attachment_path(&self, reference: &str) -> Option<PathBuf> {
        is_attachment_file(reference).then(|| self.root.join(reference))
    }

    /// The references the Notes show.
    fn shown(&self) -> io::Result<HashSet<String>> {
        Ok(self
            .notes()?
            .iter()
            .flat_map(|(_, file)| attachment_targets(&file.body))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::Scratch;
    use super::*;
    use penta_base::item_id::ItemId;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n rest";

    fn show(notes: &Notes, id: &str, images: &[&str]) {
        let body: String = images.iter().map(|r| format!("![]({r})\n\n")).collect();
        notes.edit(id, "t", &body).unwrap();
    }

    #[test]
    fn an_added_image_is_kept_byte_for_byte_beside_its_note_and_read_back() {
        let scratch = Scratch::new();
        let notes = scratch.store();
        let id = notes.create(&[]).unwrap().id;
        let reference = notes.add_attachment(&id, PNG).unwrap();
        assert!(reference.ends_with(".png") && ItemId::parse(&reference[..12]).is_some());
        assert_eq!(fs_read(&scratch, &reference), PNG);
        assert_eq!(notes.read_attachment(&id, &reference).unwrap(), PNG);
        assert_ne!(notes.add_attachment(&id, PNG).unwrap(), reference);
    }

    fn fixture(name: &str) -> std::path::PathBuf {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../base/tests/fixtures");
        base.join(name)
    }

    #[test]
    fn a_video_is_kept_beside_its_note_released_and_deleted_like_an_image() {
        let scratch = Scratch::new();
        let notes = scratch.store();
        let (a, b) = (notes.create(&[]).unwrap().id, notes.create(&[]).unwrap().id);
        let bytes = std::fs::read(fixture("small.mp4")).unwrap();
        let (added, own, shared) = (
            notes.add_attachment(&a, &bytes).unwrap(),
            notes
                .add_attachment_file(&a, &fixture("small.mp4"))
                .unwrap(),
            notes
                .add_attachment_file(&a, &fixture("small.mov"))
                .unwrap(),
        );
        assert_eq!(fs_read(&scratch, &own), bytes);
        assert_eq!(notes.read_attachment(&a, &added).unwrap(), bytes);
        show(&notes, &a, &[&own, &shared]);
        show(&notes, &b, &[&shared]);
        assert!(scratch.exists_file(&own), "a Video beside a Note stays");
        notes.delete(&a).unwrap();
        assert!(!scratch.exists_file(&own));
        assert!(scratch.exists_file(&shared));
        let refused = notes.add_attachment_file(&b, &fixture("not-a-video.txt"));
        assert_eq!(refused.unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn the_file_of_an_attachment_is_given_only_if_it_is_on_this_device() {
        let scratch = Scratch::new();
        let notes = scratch.store();
        let id = notes.create(&[]).unwrap().id;
        let reference = notes
            .add_attachment_file(&id, &fixture("small.mp4"))
            .unwrap();
        assert_eq!(
            notes.attachment_file(&reference),
            Some(scratch.0.join(&reference))
        );
        for missing in ["aaaaaaaaaaaa.mp4", "../a.png", &format!("{id}.md")] {
            assert_eq!(notes.attachment_file(missing), None, "{missing}");
        }
    }

    #[test]
    fn other_formats_are_refused_and_only_images_can_be_read() {
        let scratch = Scratch::new();
        let notes = scratch.store();
        let id = notes.create(&[]).unwrap().id;
        let error = notes.add_attachment(&id, b"II*\0 rest").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(
            notes
                .add_attachment("aaaaaaaaaaaa", PNG)
                .unwrap_err()
                .kind(),
            io::ErrorKind::NotFound
        );
        for reference in ["missing.png", "../a.png", &format!("{id}.md")] {
            let error = notes.read_attachment(&id, reference).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::NotFound, "{reference}");
        }
    }

    #[test]
    fn release_deletes_only_unshown_images_of_the_given() {
        let scratch = Scratch::new();
        let notes = scratch.store();
        let id = notes.create(&[]).unwrap().id;
        let (shown, loose, other) = (
            notes.add_attachment(&id, PNG).unwrap(),
            notes.add_attachment(&id, PNG).unwrap(),
            notes.add_attachment(&id, PNG).unwrap(),
        );
        show(&notes, &id, &[&shown]);
        notes
            .release_attachments(&id, &[shown.clone(), loose.clone(), "../x.md".into()])
            .unwrap();
        assert!(scratch.exists_file(&shown) && scratch.exists_file(&other));
        assert!(!scratch.exists_file(&loose));
        notes.release_attachments(&id, &[loose]).unwrap();
    }

    #[test]
    fn an_image_two_notes_show_stays_until_both_let_go() {
        let scratch = Scratch::new();
        let notes = scratch.store();
        let (a, b) = (notes.create(&[]).unwrap().id, notes.create(&[]).unwrap().id);
        let image = notes.add_attachment(&a, PNG).unwrap();
        show(&notes, &a, &[&image]);
        show(&notes, &b, &[&image]);
        show(&notes, &a, &[]);
        notes
            .release_attachments(&a, std::slice::from_ref(&image))
            .unwrap();
        assert!(scratch.exists_file(&image));
        show(&notes, &b, &[]);
        notes
            .release_attachments(&b, std::slice::from_ref(&image))
            .unwrap();
        assert!(!scratch.exists_file(&image));
    }

    #[test]
    fn deleting_a_note_deletes_its_images_unless_another_shows_them() {
        let scratch = Scratch::new();
        let notes = scratch.store();
        let (a, b) = (notes.create(&[]).unwrap().id, notes.create(&[]).unwrap().id);
        let (own, shared) = (
            notes.add_attachment(&a, PNG).unwrap(),
            notes.add_attachment(&a, PNG).unwrap(),
        );
        show(&notes, &a, &[&own, &shared]);
        show(&notes, &b, &[&shared]);
        notes.delete(&a).unwrap();
        assert!(!scratch.exists_file(&own));
        assert!(scratch.exists_file(&shared));
    }

    fn fs_read(scratch: &Scratch, name: &str) -> Vec<u8> {
        std::fs::read(scratch.0.join(name)).unwrap()
    }
}

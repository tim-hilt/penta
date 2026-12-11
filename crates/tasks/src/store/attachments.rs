//! Attachments (ADR-0029): `Tasks/<id>.<ext>` beside the Task files, referenced from
//! a Description as `![](<id>.<ext>)`.

use super::Tasks;
use penta_base::attachments::{extension, file_extension, is_attachment_file, new_reference};
use penta_base::markdown::attachment_targets;
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

impl Tasks {
    /// Keeps `bytes`, a PNG, JPEG, GIF, WebP, MP4 or MOV, as they are beside the
    /// Tasks; the reference to write into a Description. Fails with `InvalidData`
    /// for any other format.
    pub fn add_attachment(&self, bytes: &[u8]) -> io::Result<String> {
        let extension = extension(bytes).ok_or(io::ErrorKind::InvalidData)?;
        let reference = new_reference(extension);
        self.files.write_bytes(&self.root.join(&reference), bytes)?;
        Ok(reference)
    }

    /// Like `add_attachment`, for the file at `source`: copied, never read into
    /// memory (a long Video).
    pub fn add_attachment_file(&self, source: &Path) -> io::Result<String> {
        let extension = file_extension(source)?.ok_or(io::ErrorKind::InvalidData)?;
        let reference = new_reference(extension);
        self.files.copy_from(source, &self.root.join(&reference))?;
        Ok(reference)
    }

    /// The bytes of the Attachment `reference` names; `NotFound` if there is none,
    /// or if `reference` isn't one (so it can't reach other files).
    pub fn read_attachment(&self, reference: &str) -> io::Result<Vec<u8>> {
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

    /// Deletes those of the Attachments `references` that no Task's Description
    /// shows any more; others, and anything that isn't an Attachment, stay. This
    /// is the only way an Attachment goes besides its Task's Close (never a sweep
    /// of every unreferenced Attachment).
    pub fn release_attachments(&self, references: &[String]) -> io::Result<()> {
        if references.is_empty() {
            return Ok(()); // without reading every Task
        }
        let shown: HashSet<String> = self
            .load()?
            .values()
            .flat_map(|node| attachment_targets(&node.task.description))
            .collect();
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
}

#[cfg(test)]
mod tests {
    use super::super::tests::Scratch;
    use super::*;
    use penta_base::item_id::ItemId;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n rest";
    const JPEG: &[u8] = b"\xff\xd8\xff\xe0 rest";
    const GIF: &[u8] = b"GIF89a rest";
    const WEBP: &[u8] = b"RIFF\x01\x00\x00\x00WEBPVP8 ";

    #[test]
    fn an_added_image_is_kept_byte_for_byte_beside_the_tasks() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        for (bytes, extension) in [(PNG, "png"), (JPEG, "jpg"), (GIF, "gif"), (WEBP, "webp")] {
            let reference = tasks.add_attachment(bytes).unwrap();
            assert!(reference.ends_with(&format!(".{extension}")), "{reference}");
            assert!(ItemId::parse(&reference[..12]).is_some());
            assert_eq!(std::fs::read(scratch.0.join(&reference)).unwrap(), bytes);
            assert_eq!(tasks.read_attachment(&reference).unwrap(), bytes);
        }
    }

    fn fixture(name: &str) -> PathBuf {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../base/tests/fixtures");
        base.join(name)
    }

    #[test]
    fn a_video_is_kept_byte_for_byte_and_added_from_a_path_by_copying() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        for (name, extension) in [("small.mp4", "mp4"), ("small.mov", "mov")] {
            let bytes = std::fs::read(fixture(name)).unwrap();
            let added = tasks.add_attachment(&bytes).unwrap();
            let copied = tasks.add_attachment_file(&fixture(name)).unwrap();
            for reference in [added, copied] {
                assert!(reference.ends_with(&format!(".{extension}")), "{reference}");
                assert_eq!(std::fs::read(scratch.0.join(&reference)).unwrap(), bytes);
                assert_eq!(tasks.read_attachment(&reference).unwrap(), bytes);
            }
        }
    }

    #[test]
    fn a_file_that_is_no_attachment_is_refused() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let refused = tasks.add_attachment_file(&fixture("not-a-video.txt"));
        assert_eq!(refused.unwrap_err().kind(), io::ErrorKind::InvalidData);
        let mkv = tasks.add_attachment(b"\x1a\x45\xdf\xa3 matroska");
        assert_eq!(mkv.unwrap_err().kind(), io::ErrorKind::InvalidData);
        assert!(tasks.add_attachment_file(&fixture("missing.mp4")).is_err());
        assert!(tasks.rows().unwrap().is_empty());
    }

    #[test]
    fn a_video_is_released_closed_and_reverted_like_an_image() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let (task, other) = (
            tasks.create("a", 4, &[], None).unwrap(),
            tasks.create("b", 4, &[], None).unwrap(),
        );
        let (own, shared) = (
            tasks.add_attachment_file(&fixture("small.mp4")).unwrap(),
            tasks.add_attachment_file(&fixture("small.mov")).unwrap(),
        );
        describe(&tasks, &task.id, &format!("![]({own})\n\n![]({shared})"));
        describe(&tasks, &other.id, &format!("![]({shared})"));
        tasks.close(&task.id).unwrap();
        tasks.revert();
        tasks.commit().unwrap();
        assert!(exists(&scratch, &own));
        tasks.close(&task.id).unwrap();
        tasks.commit().unwrap();
        assert!(!exists(&scratch, &own));
        assert!(exists(&scratch, &shared));
    }

    #[test]
    fn the_file_of_an_attachment_is_given_only_if_it_is_on_this_device() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let reference = tasks.add_attachment_file(&fixture("small.mp4")).unwrap();
        assert_eq!(
            tasks.attachment_file(&reference),
            Some(scratch.0.join(&reference))
        );
        for missing in ["aaaaaaaaaaaa.mp4", "../Tags.md", "small.mp4"] {
            assert_eq!(tasks.attachment_file(missing), None, "{missing}");
        }
    }

    #[test]
    fn two_images_get_two_references() {
        let tasks = Scratch::new().store();
        assert_ne!(
            tasks.add_attachment(PNG).unwrap(),
            tasks.add_attachment(PNG).unwrap()
        );
    }

    #[test]
    fn other_formats_are_refused() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let tiff = tasks.add_attachment(b"II*\0 rest").unwrap_err();
        assert_eq!(tiff.kind(), io::ErrorKind::InvalidData);
        assert!(tasks.add_attachment(b"").is_err());
        assert!(tasks.rows().unwrap().is_empty());
    }

    #[test]
    fn only_images_can_be_read() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let task = tasks.create("a", 4, &[], None).unwrap();
        for reference in [
            "missing.png",
            "aaaaaaaaaaaa.png",
            "../Tags.md",
            &format!("{}.md", task.id),
            &format!("{}.png", task.id.to_uppercase()),
        ] {
            let error = tasks.read_attachment(reference).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::NotFound, "{reference}");
        }
    }

    fn describe(tasks: &Tasks, id: &str, description: &str) {
        tasks.edit(id, "t", description, 4, &[], None).unwrap();
    }

    fn exists(scratch: &Scratch, reference: &str) -> bool {
        scratch.0.join(reference).exists()
    }

    #[test]
    fn release_deletes_only_unreferenced_images() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let task = tasks.create("a", 4, &[], None).unwrap();
        let shown = tasks.add_attachment(PNG).unwrap();
        let loose = tasks.add_attachment(PNG).unwrap();
        let other = tasks.add_attachment(PNG).unwrap();
        describe(&tasks, &task.id, &format!("![]({shown})"));
        assert!(exists(&scratch, &loose), "nothing releases it but release");
        tasks
            .release_attachments(&[shown.clone(), loose.clone()])
            .unwrap();
        assert!(exists(&scratch, &shown));
        assert!(!exists(&scratch, &loose));
        assert!(exists(&scratch, &other));
        tasks
            .release_attachments(&[loose, "../Tags.md".into()])
            .unwrap();
    }

    #[test]
    fn an_image_shown_by_two_tasks_stays_until_both_let_go() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let (a, b) = (
            tasks.create("a", 4, &[], None).unwrap(),
            tasks.create("b", 4, &[], None).unwrap(),
        );
        let image = tasks.add_attachment(PNG).unwrap();
        describe(&tasks, &a.id, &format!("![]({image})"));
        describe(&tasks, &b.id, &format!("![]({image})"));
        describe(&tasks, &a.id, "");
        tasks
            .release_attachments(std::slice::from_ref(&image))
            .unwrap();
        assert!(exists(&scratch, &image));
        describe(&tasks, &b.id, "");
        tasks
            .release_attachments(std::slice::from_ref(&image))
            .unwrap();
        assert!(!exists(&scratch, &image));
    }

    #[test]
    fn committing_a_close_deletes_the_images_unless_another_task_shows_them() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let task = tasks.create("a", 4, &[], None).unwrap();
        let other = tasks.create("b", 4, &[], None).unwrap();
        let (own, shared) = (
            tasks.add_attachment(PNG).unwrap(),
            tasks.add_attachment(PNG).unwrap(),
        );
        describe(&tasks, &task.id, &format!("![]({own})\n\n![]({shared})"));
        describe(&tasks, &other.id, &format!("![]({shared})"));
        tasks.close(&task.id).unwrap();
        assert!(exists(&scratch, &own));
        tasks.commit().unwrap();
        assert!(!exists(&scratch, &own));
        assert!(exists(&scratch, &shared));
    }

    #[test]
    fn reverting_a_close_keeps_the_images() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let task = tasks.create("a", 4, &[], None).unwrap();
        let image = tasks.add_attachment(PNG).unwrap();
        describe(&tasks, &task.id, &format!("![]({image})"));
        tasks.close(&task.id).unwrap();
        tasks.revert();
        tasks.commit().unwrap();
        assert!(exists(&scratch, &image));
    }
}

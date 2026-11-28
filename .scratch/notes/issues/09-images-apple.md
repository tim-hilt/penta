# 09: Images in Notes on Apple

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0029, ADR-0030

**Status:** done

**Blocked by:** 07

**What to build:** Pasting or dropping a picture into a Body adds an Image beside the Note, in its Folder, shown inline. Images removed from the Body are released when the Note is left; a Note's Images are Deleted with it or its Folder; Moving a Note Moves the Images only it shows. An Image another Note shows is never Deleted or Moved away.

- [x] Store tests: add, read, release; Delete a Note and Delete a Folder releasing Images; Move with own Images, leaving shared ones
- [x] `MarkdownEditor` gets an Image source on the Note's directory
- [x] `NotesModelTests` show add and release being called
- [x] `make check` passes

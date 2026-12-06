# 13: Books storage: visible files and state

Spec: .scratch/contexts/spec.md
**ADRs:** the Books ADRs on native PDF rendering and Import

**Blocked by:** 09, 12

**Status:** done

**What to build:** Books are plain files you can see: each Book's File sits unchanged in the Books folder under its original name, with " 2" (then " 3"…) for a taken name. A Book's Item ID, file name, SHA-256, Date Imported, Highlights, Comments and Reading Progress are in a hidden `.state/<id>.json` beside them; Custom Colors and the Default Highlight Color are in `.state/preferences.json`. Listing matches each File to its state by file name, then by SHA-256 (renamed outside the app, the state follows the new name), otherwise it is a new Book. A state whose File is gone is a deleted Book. Importing a File whose SHA-256 a Book already has gives that Book; two states with the same SHA-256 merge into the lower Item ID. Delete removes the File and its state.

- [x] Import, listing, Delete and state persistence work on the new layout, tested in `penta-books`
- [x] Matching by name, by hash and as new, each tested, including rename plus edit outside the app
- [x] Name collisions get " 2", " 3"
- [x] Import dedupe and double-import merge into the lower Item ID
- [x] The Books folder shows only Books; state is hidden

Review fixes:
- A File edited outside the app under its name kept its Item ID but its state kept the old SHA-256, so a later rename lost the Markup, re-importing the old version opened the edited Book, and a double-import merge could delete the only copy of the old version. `scan` now hashes again a File modified after its state was written, and drops its details.
- An EPUB put into the folder (or, later, Synced) got no details and was listed and opened as a PDF. The details pass now reads every Book lacking details, EPUBs in the core.
- Open, for 17: two states naming the same file name with different SHA-256s are matched first come; Sync should keep them apart.

# 09: Apple: Open from Finder and Files

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0040, ADR-0020, ADR-0011

**What to build:** The Apple apps register as an editor for `.excalidraw` files without becoming the default, so "Open With → penta" in Finder and "Open in penta" or a share from Files open the file in place like Open…. Files the app already holds are handled sensibly.

**Blocked by:** 06

**Status:** in-review

- [x] `.excalidraw` is a document type with the Editor role and an Alternate handler rank; penta is not made the default app
- [x] Open With from Finder (Mac) and Open in / share from Files (iPhone, iPad) Open the file in place and tie it
- [x] A file in the app's own `Drawings` folder just opens that Drawing
- [x] A file in the Cloud Provider's `penta/Drawings` folder is Imported, with a short notice why
- [x] A file that is already some Drawing's Disk File opens that Drawing

# 09: Apple: Open from Finder and Files

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0040, ADR-0020, ADR-0011

**What to build:** The Apple apps register as an editor for `.excalidraw` files without becoming the default, so "Open With → pkm" in Finder and "Open in pkm" or a share from Files open the file in place like Open…. Files the app already holds are handled sensibly.

**Blocked by:** 06

**Status:** ready-for-agent

- [ ] `.excalidraw` is a document type with the Editor role and an Alternate handler rank; pkm is not made the default app
- [ ] Open With from Finder (Mac) and Open in / share from Files (iPhone, iPad) Open the file in place and tie it
- [ ] A file in the app's own `Drawings` folder just opens that Drawing
- [ ] A file in the Cloud Provider's `pkm/Drawings` folder is Imported, with a short notice why
- [ ] A file that is already some Drawing's Disk File opens that Drawing

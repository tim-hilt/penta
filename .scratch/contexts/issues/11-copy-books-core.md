# 11: Copy the Books core into `penta-books`

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0001, ADR-0007

**Blocked by:** 03

**Status:** done

**What to build:** The former Leaf core becomes the `penta-books` crate, copied without history. Dropped: its Automerge sync, Library document, chunks, its own Cloud Providers, OAuth and storage interface. Its FFI joins `penta-bindings`, the single UniFFI library. Its glossary becomes the Books glossary (in the glossary map) and its still-valid ADRs move beside it, renumbered from 0001. The renames Document → Book, Note → Comment, Theme → Appearance and Remove → Delete apply to the glossary, ADRs and code, and nothing mentions Leaf.

**Risky: extra testing.** About 17k lines arrive at once.

1. Before deleting anything, record the test count and names of the copied core and compare them afterwards. Every dropped test must belong to a dropped part (sync, Automerge, providers), listed in the ticket's comments.
2. Keep the EPUB, PDF-related, search, reading order, jump and Markup tests passing unchanged apart from the renames.
3. Check the Apple XCFramework builds with both cores linked as one library, and that the Drawing bindings tests still pass.
4. Record the app's binary size before and after.

- [x] `penta-books` builds in the workspace; its remaining tests pass
- [x] Automerge, Library document, chunks, providers, OAuth and the storage interface are gone
- [x] One bindings library exposes Drawings and Books; the Apple app builds and its tests pass
- [x] Books glossary and ADRs in place, renames applied, no mention of Leaf anywhere
- [x] Test inventory and binary sizes recorded in the ticket's comments

## Comments

**Test inventory** (full list: `.scratch/contexts/notes/11-test-inventory.md`). The former core had 544 tests; `penta-books` has 255 (254 run, 1 ignored timing test). 232 kept under their name with the renames (Document → Book, Note → Comment, Remove → Delete); EPUB, search (Book Search), reading order (jump, contents), listing and Library tests pass unchanged apart from the renames. 312 names are gone or replaced; all belong to a dropped part:

- Wholesale, 229: chunks 14, cloud_http 6, google_drive 40, oauth 13, onedrive 38, storage 17, sync_loop 17, webdav 21, library_doc 9, library::sync 54.
- Automerge storage and merge, replaced by plain-Rust state and JSON (new tests beside them): markup 38 (concurrent merges, Automerge text; read/write behaviour is covered again by 6 new tests), preferences 7, progress 5, state 7, doc_cache 3 (per-Import keys).
- Library 15: Library document, Imports, Device ID, migration, legacy and schema-version states, `.removing` folder (Delete renames into `.staging`).
- percent 1: `encode`, used by the cloud crate only.

Added: 23 (JSON round trips of Markup, state and Preferences; `files`; `book_cache`).

FFI tests moved to `penta-bindings`: search, jump, listing, import (the sync and Cloud ones are dropped).

**Decisions**
- Automerge is gone, so Markup, Preferences and Date Imported are plain structs stored as JSON: `<root>/<sha256>/.state.json`, `.progress`, `.details`, `<root>/.preferences.json`, as hidden files beside the File. The layout is still the hash folder; ticket 13 replaces it. serde_json, sha2 and hex stay until ticket 12.
- The Library keeps its Books in memory after one scan at open (it replaces the Library document).
- The details pass runs once per start; with no Sync there is nothing to trigger another.
- Ids of Highlights, Comments and Custom Colors come from `penta-base`'s Item ID generator.
- Books ADRs renumbered from 0001 in the order of the old numbers; the TLS one (0007) is about `penta-cloud`, listed in the spec, adapted.

**Checks**
- `make lint`, `cargo test --workspace --locked` and the macOS Apple tests (466 tests) pass; the XCFramework (device, simulator, macOS) builds with Drawings and Books in one library. iOS Simulator tests not run.
- Release macOS app executable: 6,114,960 → 7,447,888 bytes (+1,332,928, +21.8%), measured with `xcodebuild -configuration Release -destination 'platform=macOS'`. The Books surface is exported but unused by the app yet; most of the growth is quick-xml, unicode-normalization, sha2 and serde_json, so 12 should shrink it.

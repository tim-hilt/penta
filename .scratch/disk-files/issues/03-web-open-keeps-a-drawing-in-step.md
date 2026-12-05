# 03: Web: Open… keeps a Drawing in step

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0040, ADR-0019, ADR-0020, ADR-0016

**What to build:** In Chromium, the Gallery gets a folder button beside New Drawing with Open… and Import…. Open… (also ⌘O/Ctrl+O while in Drawings) makes a picked `.excalidraw` file a Drawing tied to it as its Disk File: every autosave also writes the Disk File, and edits made to the file elsewhere are merged in when the Drawing is opened and when the tab comes back to the front, also into the open Drawing. Import… makes an untied copy. The tie stays in this browser.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] The folder button offers Open… and Import… in Chromium, Import… only where the File System Access API is missing
- [ ] An Opened Drawing takes the file's name, or the next free one if taken
- [ ] An Opened Drawing is a normal Drawing in the Gallery and in Cloud Backing
- [ ] Every autosave writes the Disk File through the core's exchange; viewing without changing never writes it
- [ ] Edits to the Disk File made outside the app appear on opening and on returning to the tab, merged per Element; on the open Drawing as no undo step and without disturbing an Element being edited
- [ ] The file handle and the last-exchanged bytes are kept per Device (IndexedDB, OPFS outside the Context folder), never Synced
- [ ] Import… makes a Drawing that is not tied; an Item ID already in the Gallery gets a fresh one
- [ ] Vitest tests over `MemoryStorage` with a fake Disk File cover Open, Import, autosave writes and outside edits

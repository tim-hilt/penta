# 06: Apple: Open… keeps a Drawing in step

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0040, ADR-0019, ADR-0020, ADR-0007

**What to build:** On Mac, iPad and iPhone, the Gallery gets a folder button beside New Drawing with Open… and Import… (also in the Mac's File menu, Open… on ⌘O). Open… makes a picked `.excalidraw` file a Drawing tied to it as its Disk File: every autosave also writes it, and edits made to it elsewhere are merged in when the Drawing is opened and when the app becomes active, also into the open Drawing. Import… makes an untied copy. The tie stays on this Device and survives relaunches.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Folder button with Open… and Import… in the Gallery; Open… and Import… in the Mac's File menu, Open… on ⌘O
- [ ] An Opened Drawing takes the file's name, or the next free one if taken, and is a normal Drawing in the Gallery and Cloud Backing
- [ ] The grant is kept as a security-scoped bookmark (as for the iCloud Drive folder) and survives a relaunch
- [ ] Every autosave writes the Disk File through the core's exchange, with coordinated, security-scoped access; viewing without changing never writes it
- [ ] Edits to the Disk File made outside the app appear on opening and when the app becomes active, merged per Element; on the open Drawing as no undo step
- [ ] The bookmark and last-exchanged bytes live outside Documents and outside the Sync state
- [ ] Import… makes a Drawing that is not tied
- [ ] XCTest with temporary folders as Disk Files covers Open, Import, autosave writes, outside edits and the relaunch

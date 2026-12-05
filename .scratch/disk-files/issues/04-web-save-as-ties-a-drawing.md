# 04: Web: Save As… ties a Drawing to a new file

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0040, ADR-0019

**What to build:** In Chromium, Save As… (⇧⌘S/Ctrl+Shift+S) writes the open Drawing to a file picked with a save picker starting in Downloads, renames the Drawing after it, and ties it: from then on the Drawing is kept in step with that Disk File. Two Drawings never share one Disk File.

**Blocked by:** 02, 03

**Status:** ready-for-agent

- [ ] Save As… in the main menu, Chromium only
- [ ] The picker starts in Downloads with the Drawing's name; the Drawing takes the chosen name, or the next free one if taken
- [ ] After Save As…, autosaves write the new Disk File
- [ ] Save As… of a Drawing that already has a Disk File moves the tie to the new file; the old file stays as it is
- [ ] Opening a file that is already some Drawing's Disk File (same Item ID) opens that Drawing
- [ ] Save As… onto another Drawing's Disk File replaces the file and ends the other Drawing's tie
- [ ] Renaming the Drawing in the app later leaves the Disk File's name alone
- [ ] ⇧⌘S works only while a Drawing is open

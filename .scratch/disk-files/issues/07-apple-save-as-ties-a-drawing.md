# 07: Apple: Save As… ties a Drawing to a new file

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0040, ADR-0019

**What to build:** Save As… (⇧⌘S on the Mac) writes the open Drawing to a picked file, renames the Drawing after it, and ties it, as on the web. Two Drawings never share one Disk File.

**Blocked by:** 02, 06

**Status:** ready-for-agent

- [ ] Save As… in the main menu and the Mac's File menu, on ⇧⌘S
- [ ] The Drawing takes the chosen name, or the next free one if taken; later renames leave the Disk File alone
- [ ] After Save As…, autosaves write the new Disk File
- [ ] Save As… of a Drawing with a Disk File moves the tie; the old file stays
- [ ] Opening a file that is already some Drawing's Disk File (same Item ID) opens that Drawing
- [ ] Save As… onto another Drawing's Disk File replaces the file and ends the other Drawing's tie

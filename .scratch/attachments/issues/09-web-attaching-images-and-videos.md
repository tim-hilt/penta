# 09: Web: attaching Images and Videos

Spec: .scratch/attachments/spec.md
**ADRs:** ADR-0044, ADR-0029

**What to build:** The web user attaches from their computer. An Attach button in the Description and Body opens a file picker for images, MP4 and MOV. Paste and drop take Videos as well as Images. Attachments go in at the cursor, each on its own line, in the order chosen; without a cursor, at the end.

**Blocked by:** 08

**Status:** ready-for-agent

- [ ] Attach opens a file input accepting `image/*,video/mp4,video/quicktime`, several at once
- [ ] Paste and drop of Images and Videos work in Tasks and Notes
- [ ] Placement follows the cursor rules, in order
- [ ] Unsupported formats are refused with a short message
- [ ] Covered in browser tests

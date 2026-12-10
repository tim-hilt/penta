# 07: Apple: attaching Videos

Spec: .scratch/attachments/spec.md
**ADRs:** ADR-0044, ADR-0029

**What to build:** The user attaches Videos as they do Images. The Photos picker offers videos too, loaded as files and copied into the store, never held in memory. Paste and drag-and-drop take MP4 and MOV: from Finder on the Mac, from Photos and Files on the iPad. Any other video format is refused with a short message.

**Blocked by:** 03, 05, 06

**Status:** ready-for-agent

- [ ] The picker offers photos and videos together; mixed picks keep picking order
- [ ] A long Video attaches without its bytes in memory (added from a file)
- [ ] Paste and drop of MP4 and MOV work in Descriptions and Bodies
- [ ] An unsupported video is refused with a short message and nothing is inserted
- [ ] Covered in the model and insert tests with the MP4 and MOV fixtures

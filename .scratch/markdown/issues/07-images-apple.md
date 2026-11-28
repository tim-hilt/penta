# 07: Paste, drop and show Images on Apple

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0028, ADR-0029

**Status:** done

**Blocked by:** 02

**What to build:** On Apple, pasting or dropping a picture into a Description stores it as an Image beside the Task. A line `![](…)` is inserted, and the Image shows inline at most at the editor's width, with the raw reference visible when the caret is on its line. PNG, JPEG, GIF and WebP are kept byte for byte, and anything else (TIFF, HEIC) is stored as PNG. Pasting a picture into the Title does nothing. VoiceOver announces "Image".

- [x] The Markdown module reports a text's Image targets (tested)
- [x] The Tasks store adds an Image (bytes → reference, with the file beside the Tasks) and reads one back (tested on a temporary folder)
- [x] Both bindings expose add and read
- [x] `MarkdownEditor` handles paste and drop, and draws Images as attachments
- [x] Unit test: TIFF/HEIC become PNG, and PNG passes through byte for byte
- [x] Checked by eye on mac, ipad and iphone
- [x] `make check` passes

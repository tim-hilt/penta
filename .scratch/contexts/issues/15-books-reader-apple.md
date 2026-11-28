# 15: Books Reader on Apple

Spec: .scratch/contexts/spec.md
**ADRs:** Books ADRs

**Blocked by:** 14

**Status:** done

**What to build:** Opening a Book shows the Reader for PDF and EPUB, filling the whole window, with back returning to the Books Gallery: Table of Contents, Jump and Back, Document Search, Highlights with Comments, Page Style and Page Colors, Immersive Mode and Reading Progress, kept in the Book's state.

- [x] The Reader opens PDFs and EPUBs full-window; back returns to the Gallery
- [x] Highlights and Comments are kept and shown again after reopening
- [x] Reading Progress returns to where the user left off
- [x] Table of Contents, Jump, Back, Document Search and Immersive Mode work
- [x] ⌘1–⌘5 are disabled while a Book is open
- [x] The Reader's tests moved and passing; screenshots checked by eye

Notes: tests run on the iOS Simulator (810 pass; the macOS test host hangs here). Screenshots checked for iPhone and iPad (`make screenshot DEVICE=… SCREEN=reader`); the Mac one can't be taken here (window capture fails). The Settings screen has no Highlight Colors section yet, so the Default Highlight Color can't be changed there.

Review: the Mac Reader screenshot (`SCREEN=reader`) was taken at review: full window, sidebar hidden, back button shown. macOS tests (772) ran too.

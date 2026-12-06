# 16: Books settings and links

Spec: .scratch/contexts/spec.md
**ADRs:** none

**Blocked by:** 08, 15

**Status:** in-review

**What to build:** Settings, the app's single one, gains a Books section: Page Style (Light Pages, Dark Pages, Match Appearance), Page Colors and Highlight Colors. `penta://books/<id>` opens a Book.

- [x] Books section in Settings on iPhone, iPad and Mac
- [x] "Match Appearance" follows the app's Appearance
- [x] `penta://books/<id>` opens the Book; unknown Item IDs show the Books Gallery
- [x] Covered by the navigation model's tests

Notes: the Library moved up to `PentaApp` so Settings and the window share one Library (the Mac Settings scene had its own environment before). Settings shows Page Style, Page Colors and Highlight Colors, with Custom Colors added by "+" and removed in Edit mode. `AppLinks` now owns the window's `penta://` handling; tests in `AppNavigationTests` cover Drawing and Book links, including unknown Item IDs.

Screenshots checked for iPhone, iPad and Mac (`make screenshot DEVICE=… SCREEN=settings`).

Tests: `make check` passes; the full iOS suite passed except one unrelated `ReaderEPUBViewTests` scroll-position test that passed on rerun (filed as 18).

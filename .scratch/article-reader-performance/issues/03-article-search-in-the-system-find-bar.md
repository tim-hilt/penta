# 03: Article Search in the system find bar

Spec: .scratch/article-reader-performance/spec.md
**ADRs:** none

**What to build:** Article Search uses the system find bar, as the Books' Reader does: the text view's own find interaction on iOS and iPadOS, and its find bar with incremental search on macOS. The toolbar magnifier opens it, and ⌘F, ⌘G and ⇧⌘G work.

The system does the work and keeps up as the user types:
- It shows "3 of 12".
- Next and previous go around at either end.
- It marks every match, the current one more strongly, and scrolls to it.
- Closing the bar removes the marks.

Removed with it: the hand-made find bar, the Reader's match state and marking, and the Apple model's Article Search call and its binding. The core's Article Search stays for the web app. `-UITestingFindInArticle` opens the bar with "the" filled in.

**Blocked by:** 02 (The Reader scrolls its text view itself)

**Status:** ready-for-human

- [x] New Bookmarks UI test: `-UITestingFindInArticle` shows the system find bar with a match count, and Next moves the count
- [x] Same UI test file: the magnifier opens the find bar
- [ ] Checked by eye on mac, ipad and iphone (ipad and iphone done; mac screenshot fails here: "could not create image from window")
- [x] `make check` passes

## Comments

Review: the Mac had no ⌘G/⇧⌘G; Edit > Find now acts on the Article Reader too (`ReaderCommands`). A hosted-view test covers the find bar scrolling to a match far down (on iOS it was snapped back to the top until the reader had scrolled; fixed) and ⌘G/⇧⌘G going around on the Mac. Left for a human: the Mac by eye (`make screenshot DEVICE=mac` needs Screen Recording permission).

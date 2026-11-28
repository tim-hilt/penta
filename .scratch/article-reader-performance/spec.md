# Article Reader: fast on long Articles, with the system find bar

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0028, ADR-0034, Bookmarks ADR-0001, Bookmarks ADR-0002

## Problem Statement

A long Article, like the Zephyr 4.5.0 release notes (≈300k UTF-16 units, 2,053 links), is sluggish in the Reader on iPhone. Scrolling stutters and hitches each time it comes to rest. Article Search lags on every keystroke and mostly finds text the user can't see: 98% of the matches for "zephyr" are inside link addresses, so "1 of 2806" jumps to places with nothing marked. Its find bar is a hand-made one, unlike the system find bar of the Books' Reader.

## Solution

- The Reader lays out and draws only what is on screen and near it, so a long Article scrolls as smoothly as a short one.
- The Reader shows an Article with each link reduced to its text. The link addresses are no longer laid out, hidden or searched.
- Article Search uses the system find bar, as the Books' Reader does: the bar, the match count, next and previous, and the marks all come from the system. It only finds text the user sees.
- Reading Progress is saved when scrolling comes to rest without reloading the library, so there is no hitch.
- Markup and Reading Progress keep their stored offsets into the Article (Bookmarks ADR-0002). Nothing already saved or Synced changes.

## User Stories

1. As a reader on iPhone, I want a long Article to scroll smoothly, so that reading it feels like any other text.
2. As a reader, I want flinging to the end of a long Article to keep up with my finger, so that I can skim quickly.
3. As a reader, I want scrolling to come to rest without a hitch, so that Reading Progress being saved goes unnoticed.
4. As a reader, I want a long Article to open quickly, so that I'm not waiting on it.
5. As a reader, I want a long Article to reopen where I left off, so that Reading Progress still works.
6. As a reader on iPhone, iPad and Mac, I want the system find bar in the Reader, so that Article Search looks and works like find everywhere else, and like in Books.
7. As a reader, I want the magnifier in the toolbar to open the find bar, so that I can still find it.
8. As a Mac or iPad keyboard user, I want ⌘F, ⌘G and ⇧⌘G to open the find bar and step through the matches, so that the shortcuts I know work.
9. As a reader, I want the find bar to show "3 of 12", so that I know how many matches there are and where I am.
10. As a reader, I want next and previous to go around at either end, so that I can cycle through the matches.
11. As a reader, I want every match marked and the current one marked more strongly, so that I can see them while scrolling.
12. As a reader, I want Article Search to find only text I can see, so that every match it jumps to is visibly marked.
13. As a reader, I want Article Search to keep up as I type, even for a single letter in a long Article, so that typing never stalls.
14. As a reader, I want Article Search to ignore case by default and offer the system's options (whole word, starts with), so that it behaves like find elsewhere.
15. As a reader, I want closing the find bar to remove the marks, so that the Article is clean again.
16. As a reader, I want links to show only their text and still open in the browser when tapped, so that reading isn't cluttered by addresses.
17. As a reader, I want to Highlight text that includes a link, so that marking up works the same everywhere in the Article.
18. As a reader, I want my existing Highlights and Comments to appear exactly where they were, so that nothing I marked moves.
19. As a reader, I want a Highlight I made before this change that ends inside a link's address to end at the link's text, so that it is still shown.
20. As a reader with several Devices, I want Markup and Reading Progress made on an updated Device to land in the same place on another one, so that Sync keeps working.
21. As a reader, I want a Highlight's quoted text to be the Article's text as saved, so that Highlights can still be found by their text if needed.
22. As a reader, I want tapping on Markup to open its popover over the right text, wherever the Article is scrolled, so that editing Markup still works.
23. As a reader, I want tapping beside or on the text to toggle Immersive Mode, so that it works as before.
24. As a reader, I want selecting text to still offer Highlight and Comment first, so that marking up is unchanged.
25. As a reader, I want images in an Article to show as before, so that nothing is lost.
26. As a reader using VoiceOver, I want headings, images and links to be announced as before, so that the Reader stays accessible.
27. As a user with a small Device, I want a long Article to use little memory, so that the app isn't killed in the background.

## Implementation Decisions

- **Article Text (core, new).** A pure function in the Bookmarks crate turns an Article's Markdown into the text the Reader shows: each link `[text](address)` becomes its `text`. Images, headings, lists, emphasis, code and quotes stay as Markdown, so styling stays as in ADR-0028. It returns:
  - the Article Text,
  - the links, as ranges of the Article Text with their addresses,
  - conversions both ways between Article Text offsets and Article offsets (UTF-16). An Article offset inside a removed part maps to where that part was.

  It is exposed through the bindings as an object, so the Reader can convert offsets at its edge. Add **Article Text** to the Bookmarks glossary (analogous to Books' Book Text).
- **The store is unchanged.** Markup, Reading Progress and Sync stay in Article offsets (Bookmarks ADR-0002). The Reader converts:
  - when reading Markup and Reading Progress, Article → Article Text;
  - when adding a Highlight or Comment and saving Reading Progress, Article Text → Article.

  A Highlight's quoted text is taken from the Article, not the Article Text.
- **Styling.** The Reader styles the Article Text with the existing Markdown styling and sets the link attribute from the core's link ranges, since the text no longer holds link syntax. Hidden 0.01 pt runs are no longer used for links in the Reader. The editors' Live Preview is unchanged.
- **The text view scrolls itself.** The Reader's text view does its own scrolling (`UITextView` on iOS and iPadOS; `NSTextView` in its `NSScrollView` on macOS), replacing the SwiftUI `ScrollView` that held a non-scrolling, full-height text view. TextKit 2 then lays out and draws only around the viewport.
- **Reading Progress and positions** are read from and set on the text view's own scroll position. Offset↔point lookups lay out only up to the offset they need, never the whole document. The margin, the 680 pt reading width (as text container insets) and the restore-once behaviour stay.
- **Article Search uses the system find bar:**
  - The text view's own find interaction on iOS and iPadOS, and its find bar with incremental search on macOS.
  - The toolbar magnifier presents it; ⌘F/⌘G come with the system.
  - The system finds, counts, marks and scrolls, over the Article Text only.
  - The hand-made find bar, the match state and the marking in the Reader go away, and so do the Apple model's Article Search call and its binding. The core's Article Search stays for the web app.
  - `-UITestingFindInArticle` presents the bar with "the" filled in.
- **Saving Reading Progress** no longer reloads the whole library. The model updates the one Bookmark it saved, and the core's save reads the Bookmark's file once.
- **Leftovers.** The text view's text is set only when the Article changes, tracked by the coordinator, not by comparing the whole text on every update.

## Testing Decisions

- Tests check behaviour at the highest seam: what the Reader shows and where Markup and Reading Progress land. They don't check how TextKit lays out.
- **Core (Rust, in-file tests), the main seam:**
  - Article Text of links, nested inline formatting in link text, images left alone, and text without links (unchanged).
  - Offset conversion both ways, including emoji (UTF-16) and offsets inside a removed address.
  - A Highlight made in Article Text offsets round-trips through the store to the same Article Text range.
  - Prior art: the store's Article Search and Reading Progress tests.
- **Model (Swift Testing, `BookmarksModelTests`):**
  - Highlights, Comments and Reading Progress set from the Reader land at the right Article offsets.
  - Saving Reading Progress doesn't reload the list.
- **Hosted view (Swift Testing):** Prior art for driving a hosted reader is `ReaderEPUBViewTests`; for a generous time budget, `CanvasRendererTests`. On a generated long Article (thousands of linked paragraphs):
  - Opening lays out only part of the text.
  - Opening and restoring Reading Progress near the end stay within that budget.
  - A tap on a Highlight opens its popover when scrolled far down.
- **UI test (new Bookmarks UI test file):**
  - `-UITestingFindInArticle` shows the system find bar with a match count.
  - Next moves the count.
  - The magnifier opens the bar.
- **By eye:** `make screenshot` on mac, ipad and iphone, and the Zephyr release notes Saved on an iPhone.

## Out of Scope

- The web app's Reader and its Article Search. The core's Article Search stays as it is.
- Accent-insensitive Article Search. The system find bar ignores case but not accents. Bookmarks Search (the list) is unchanged.
- Changing the extractor's output or the stored Article format.
- Live Preview in the Tasks and Notes editors.
- The Books' Reader.

## Further Notes

Measured on an M-series Mac at iPhone width (iPhone is slower):

| | Before | After (expected) |
|---|---|---|
| Article size | 297,854 units, of which ~202k are hidden link addresses | ~100k units |
| Full layout | ~210 ms | ~80 ms |
| Text view height | 63,740 pt, drawn as one view | only the viewport is drawn |
| Marking 9,931 matches for "d" on each keystroke | ~45 ms, plus 9–16 ms of core search re-reading the file | — |

Reading Progress saving read the file three times, then reloaded every Bookmark.

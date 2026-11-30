# Lighter lists: cached Tasks, Covers off the main thread, Markup without restyling

Status: ready-for-agent
**ADRs:** ADR-0020, ADR-0021, ADR-0023, ADR-0028, ADR-0034, Bookmarks ADR-0002

## Problem Statement

Three costs, found while fixing typing lag in Notes and Descriptions, stay in the app:

- **Tasks.** Every Task operation reads and parses every Task file again: each list, each change, each Filter count, and each row's Subtasks. Showing a Filter after a change reads the folder at least twice (Filters list with counts, then the Filter's Groups), plus once more for every row that asks for its Subtasks. The more Tasks there are, the slower every Tasks screen gets, on every Device and in the web app.
- **Bookmarks.** A Bookmark's Cover is read and decoded on the main thread, inside the list row, the first time the row appears. Scrolling quickly through many Bookmarks can stutter. The Books Gallery already loads its Covers in the background.
- **Article Reader.** Adding, recolouring or removing a Highlight or Comment restyles the whole Article's Markdown before drawing the Markup again. On a long Article that is a noticeable pause after each action. It's a one-off cost per action, not per frame.

## Solution

- The Tasks core keeps the Tasks it has read in memory and reads a Task file again only when the file changed: written here, by Sync or by another tool. What the lists show is unchanged.
- A Bookmark row shows its placeholder at once and its Cover as soon as it's decoded in the background, as Book cells do. Bookmark Details does the same.
- Changing Markup in the Reader redraws only the Markup. The Article's text and styling stay as they are.

## User Stories

1. As a user with hundreds of Tasks, I want a Filter to open quickly, so that checking what's next doesn't keep me waiting.
2. As a user, I want Closing a Task to update the list at once, so that working through a list feels quick.
3. As a user, I want Reverting Closes to bring the Tasks back at once, so that I can trust Revert.
4. As a user, I want creating a Task with Quick Add to show it in the list without a pause, so that I can capture several in a row.
5. As a user, I want editing a Task's Title, Priority or Tags to show in the list at once, so that the list keeps up.
6. As a user, I want dragging a Task within a Filter or onto another Task to stay smooth, so that ordering and making Subtasks feel direct.
7. As a user, I want Tasks with Subtasks to show their Subtasks without slowing the list down, so that big projects stay usable.
8. As a user, I want the Filters list with its counts to show quickly, so that I can pick a Filter without waiting.
9. As a user, I want picking a Blocker to offer the candidates quickly, so that Blocked by is easy to set.
10. As a user with several Devices, I want Tasks changed by Sync to show their new state, so that the cache never shows stale Tasks.
11. As a user with several Devices, I want Tasks Deleted by Sync to leave the lists, so that Closed Tasks don't come back.
12. As a user with several Devices, I want Tasks added by Sync to appear, so that nothing is missing.
13. As a user who edits Task files with another tool, I want my edits to show in the app, so that the files stay the source of truth (ADR-0021).
14. As a user, I want a Task file that is malformed or named wrongly to stay out of the lists, as before, so that broken files don't break the app.
15. As a user, I want a Tag found on a Task but missing from the Tags to come back, grey, as before (ADR-0023), so that a Tag is never lost.
16. As a user, I want a Parent missing or a Parent cycle left by Sync to be repaired in what the lists show, as before, so that the lists stay sane.
17. As a web app user, I want the same fast Tasks lists, so that the browser keeps up with the native app.
18. As a user on a small Device, I want the Tasks kept in memory to take little space, so that the app isn't killed in the background.
19. As a user with many Bookmarks, I want scrolling the Bookmarks list to stay smooth, so that I can skim my saved pages.
20. As a user, I want a Bookmark row to appear at once with a placeholder, so that the list never waits for an image.
21. As a user, I want the Cover to fade in once it's ready, as Book Covers do, so that the two lists feel alike.
22. As a user, I want a Cover I've already seen to show at once when I scroll back, so that the list doesn't flicker.
23. As a user, I want a Cover that can't be read to leave the placeholder, so that a broken image breaks nothing.
24. As a user, I want Bookmark Details to show the Cover without blocking the sheet, so that opening it is instant.
25. As a user, I want a Bookmark Deleted or changed by Sync to drop its old Cover, so that I never see a wrong Cover.
26. As a reader, I want a new Highlight to appear at once, even in a long Article, so that marking up keeps pace with reading.
27. As a reader, I want removing a Highlight to clear it at once and leave the text styled as before, so that code blocks, headings and links look unchanged.
28. As a reader, I want recolouring a Highlight to update at once, so that choosing a colour feels direct.
29. As a reader, I want adding or removing a Comment to update its dotted underline at once, so that I can see what's commented.
30. As a reader, I want the Reader to keep its scroll position when Markup changes, so that I don't lose my place.
31. As a reader, I want Markup that overlaps a code block to show on top of it and, once removed, give back the code block's tint, so that nothing is left behind.
32. As a reader, I want Markup changed by Sync to show the same way, so that Devices agree.

## Implementation Decisions

### Tasks: Task files cached by stamp (core)

- The Tasks store (the `Tasks` type in the Tasks crate) keeps, per Task file name, the last parsed Task (the internal node plus its Tags) and the file's **stamp** (modification time and size, already given by `Files::list`).
- Loading still lists the folder each time; that is the cheap part and is what notices outside writers. A file whose name and stamp match the cache isn't read. A changed or new file is read and parsed; an entry whose file is gone is dropped.
- No separate invalidation on writes. A write here changes the stamp, so the next load reads it again. That one path covers writes here, Sync (the cloud engine writes the files directly) and other tools alike.
- Cached entries hold what the file said, before `repair`, pending Closes and Blocker resolution. Those still run on every load over a copy, so the rules of ADR-0021, ADR-0026 and ADR-0037 are unchanged.
- Files that aren't Tasks (malformed, or named other than by their id) are cached as "not a Task" by stamp too, so they're not parsed again.
- Tags: a Tag found on a Task but missing from the Tags file must still be added back (ADR-0023). The store may skip that step when no Task file and not the Tags file changed since the last load, but must not skip it otherwise.
- The cache sits behind a `Mutex` in the store; it's internal and needs no new public interface. The bindings, the web crate and the Swift and web models stay as they are.
- `commit` and `delete_tag` may keep reading files directly; they're rare.
- Memory: one parsed Task per file, about the size of the file. No limit.
- Filters (also re-read on every call) are out of scope. They're few files; they can use the same approach later.

### Bookmarks: Covers decoded off the main thread (Apple)

- The Bookmarks model gets an async Cover lookup, like `LibraryModel.savedCover(for:)`. It answers from the in-memory cache at once, or else reads the Cover through the store and makes the 240 px thumbnail in a detached task, then keeps it in the cache.
- The synchronous Cover lookup goes away. The Bookmark row and Bookmark Details hold the Cover in view state and load it in a `.task` keyed by the Bookmark's id, as `BookCell` does. The placeholder (bookmark symbol) shows until then. In the list the Cover fades in.
- Sync and Delete keep clearing the cache as today. A row whose Bookmark changed reloads by its task key.
- Nothing changes in the core.

### Reader: Markup repainted without restyling (Apple)

- `ArticleBody.update` restyles (Markdown styling plus links) only when the Article Text changes. When only the Markup changes, it clears what the old Markup drew and draws the new Markup.
- Clearing must give back the styling underneath, e.g. the code-block tint, which also uses the background colour. The chosen mechanism must achieve this without restyling the whole Article. Either:
  - Markup is drawn as TextKit 2 rendering attributes on the text layout manager, so the text storage keeps only the Markdown styling. Clearing removes the rendering attributes. This is preferred if hit-testing, the system find bar and Markup taps keep working.
  - or, for the ranges of old Markup only, the background and underline attributes are reset from the styled text before the new Markup is drawn.
- Markup taps (`MarkerDisplay`) and Highlight and Comment offsets are unchanged (Bookmarks ADR-0002). So are Highlight Colors (ADR-0034).

## Testing Decisions

- Tests check behaviour through the highest seam: what a call returns and how much work it did. They don't check how the cache or the attributes are stored.
- **Tasks core (Rust, in-file tests in the store), the main seam:** `Tasks` over a `Files` that counts reads, wrapping `MemoryFiles` (a small test double in the test module). Prior art: the store's tests over `MemoryFiles`.
  - Listing twice reads each Task file once.
  - A change here (edit, add Tag, close and commit) shows in the next listing, and only the changed file is read again.
  - A file rewritten behind the store's back (as Sync does) is read again and shows its new state. A removed one leaves the lists. A new one appears.
  - A malformed file and a misnamed copy (`<id> 1.md`) stay out of the lists and aren't parsed again while unchanged.
  - A Tag carried by a Task but missing from the Tags file is added back after the Tags file is replaced (ADR-0023).
  - Repair, pending Closes and Blockers behave as before. The existing store tests pass unchanged.
- **Tasks benchmark (optional, not blocking):** an ignored release test that lists a Filter over 1,000 generated Task files before and after, as `make bench` does for Drawings. Record the numbers in the ticket.
- **Bookmarks model (Swift Testing, `BookmarksModelTests`):** the async Cover lookup gives the Cover for a Bookmark with one, none for one without or with unreadable bytes, and the cached image on the second call. Prior art: the existing `cover(of:)` expectation there.
- **Reader (Swift Testing, `ArticleTextViewTests`):** on the generated long Article, changing only the Markup leaves the Markdown styling alone (e.g. a code block's tint is back after a Highlight over it is removed). Adding then removing a Highlight leaves the text's attributes as they were before. A tap on a Highlight still lands on it.
- **UI tests:** the existing Tasks and Bookmarks UI tests must pass. No new UI test.
- **By eye:** `make screenshot SCREEN=tasks` on mac, ipad and iphone.

## Out of Scope

- Caching Filters, the Tags file, Notes, Bookmarks or Books listings.
- Changing what the Swift Tasks model asks for, e.g. asking for Subtasks once per list instead of per row.
- Changing the Cover format, size or the 240 px limit.
- The web app's Bookmarks list and Reader.
- Watching the file system for changes. The listing's stamps do that job.

## Further Notes

- Found by the agent that fixed typing lag in Notes and Descriptions (commit "typing in Notes and Descriptions no longer restyles and relists on every keystroke").
- File stamps are nanosecond modification times plus size on disk, and a write counter plus size in `MemoryFiles`. A rewrite always changes them.

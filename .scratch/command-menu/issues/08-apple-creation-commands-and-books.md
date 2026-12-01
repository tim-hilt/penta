# 08: Apple: creation and navigation Commands, Books

Spec: ../spec.md
**ADRs:** ADR-0001, ADR-0017, ADR-0023

**Status:** in-review

**Blocked by:** 02, 07

**What to build:** Ticket 02's Commands on Apple, with the Quick Add field. Books join: Book Items by Title, file name and Author, opening as from the Gallery, and Import Book, which opens the system's file picker and then shows the Books Gallery.

- [x] Everything 02 checks, on Apple
- [x] Book rows found by Title, file name and Author; Book Text not searched
- [x] Import Book opens the file picker, then the Gallery
- [x] UI test: ⌘Return adds a Task without switching Context
- [x] make check passes

**Notes:** ⌘Return is the Go menu's "Add Text as Task" (a text field takes the key before a button of the view); XCUITest's ⌘Return does not reach the simulator, as with Escape (07), so the UI test adds the Task with Return on the "New Task '<text>'" row; the ⌘Return path is by `AppNavigation.addTypedTextAsTask`. Filter, Theme and Appearance Commands are left out of the Apple rows until 09. The clipboard is read when the menu opens (iOS only when it holds a link).

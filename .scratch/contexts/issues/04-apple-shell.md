# 04: Apple shell: five Contexts

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0013

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** The Apple app opens on a five-Context navigation: Tasks, Notes, Drawings, Bookmarks, Books, as a tab bar on iPhone, a tab bar that expands into a sidebar on iPad, a sidebar on Mac (`TabView`, `sidebarAdaptable`). Drawings works as today; an open Drawing fills the whole window and back returns to the Drawings Gallery. Tasks, Notes, Bookmarks and Books show a native empty state with the Context's icon, name and "Coming soon". One navigation model owns the selected Context, the open Item and the last Context, kept per Device. Settings is a gear on every Context's root screen on iPhone and iPad, ⌘, on Mac. A Go menu on Mac switches Contexts with ⌘1–⌘5, disabled while a Drawing is open. The Swift code is grouped per Context, the shell at the top level.

- [x] Five tabs in the fixed order with SF Symbols `checklist`, `note.text`, `scribble.variable`, `bookmark`, `books.vertical`
- [x] An open Drawing hides the tab bar and sidebar; back returns to the Drawings Gallery
- [x] Placeholders for Tasks, Notes, Bookmarks and Books
- [x] The app reopens the last Context; Tasks on first launch
- [x] The Settings gear sits at the same spot of every Context's root toolbar on iPhone and iPad; ⌘, on Mac
- [x] ⌘1–⌘5 in a Go menu on Mac, disabled while a Drawing is open
- [x] Unit tests on the navigation model: switching, last Context restored, ⌘ availability
- [x] The Gallery flow UI test reaches Drawings through its tab; `make screenshot` still opens the sample Drawing
- [x] Screenshots for iPhone, iPad and Mac checked by eye (Mac sidebar checked at the review of 11–15, when capture worked; the Go menu is covered by tests only)

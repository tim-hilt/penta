# 12: Web tracer bullet: Bookmarks in the web app

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0014, ADR-0018, ADR-0023, ADR-0033, Bookmarks ADR-0001, Bookmarks ADR-0002

**Status:** done

**Blocked by:** 04, 05, 11

**What to build:** The `penta-bookmarks` store, extraction and Save in the hand-written wasm bindings. The web Bookmarks view replaces the placeholder and works like the Apple app:
- an empty state, and an Add button with a Save dialog: pasting an Address downloads the page and its images through the CGI script; the dialog has the Title, Tags and Article toggle
- the list newest Saved first, with Tags, Tag narrowing and the Article mark; tap → Reader or Open Page
- the Reader shows the Article with images, read-only, in Markdown styling built like `DescriptionField`'s rendering, following Appearance
- Bookmark Details through a row's context menu, with rename, Tags, Add Article, Drop Article (confirmed) and Delete (confirmed)

Refusals and failures from the script are shown, and the Bookmark is Saved with its Address only. `/bookmarks/<id>` opens Bookmark Details. `Bookmarks/` is kept in the Origin Private File System.

- [x] `BookmarksModel.test.ts` shows the view calling the store and the fetch going through the script
- [x] A refused or failing download Saves the Address only, with the reason shown
- [x] `make screenshot DEVICE=web SCREEN=bookmarks` and `SCREEN=article` checked in light and Dark mode
- [x] `make check` passes

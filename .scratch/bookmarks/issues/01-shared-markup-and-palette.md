# 01: Shared Markup and one Highlight Colors palette

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0017, ADR-0020, ADR-0023, Books ADR-0006

**Status:** done

**Blocked by:** None (can start immediately)

**What to build:** Bookmarks and Books are going to share one Markup model and one palette, so this prefactor makes that possible. Move the Markup model (Highlights, Comments, colors), its JSON and its merge, plus the Highlight Colors preferences (built-in colors, Custom Colors, Default Highlight Color), out of `penta-books` into one place both Contexts can use: `penta-base` or a small shared crate, without adding to `penta-drawing`'s dependencies. Books keeps its own PDF and EPUB anchors. The palette moves out of the Books folder into a Synced file of its own beside the Context folders, as `Tags/tags.json` is, with its own merge hook. A one-off migration carries an existing Books palette over. Nothing changes for the user.

- [x] The Books Markup and Preferences tests move with the code and pass unchanged
- [x] A migration test: an old Books palette (Custom Colors, Default Highlight Color) shows up in the new file and is gone from the Books folder
- [x] Sync test: a Custom Color added on one Device reaches the other through the new file
- [x] Apple and web Books read and write the palette from the new place
- [x] An ADR records the move of the palette out of the Books folder
- [x] `make check` passes

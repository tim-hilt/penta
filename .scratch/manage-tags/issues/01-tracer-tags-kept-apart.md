# 01: Tracer: Tags kept apart, listed in Settings (Apple)

Spec: .scratch/manage-tags/spec.md
**ADRs:** ADR-0021, ADR-0023

**What to build:** A Tag exists from when it is first put on an Item until it is Deleted. Tags live in the Tags file beside the Context folders, not only on the Items. Putting a Tag on a Task adds it to the Tags, and so does reading a Task that carries a Tag the app doesn't know. Tag suggestions come from the Tags, so a Tag no Task carries any more is still suggested, and Task files are no longer read to find Tags. Settings get a Tags section with one entry, "Manage Tags", that opens a page listing every Tag alphabetically, or "No Tags". On the Mac the page opens inside the Settings window; on iPhone and iPad it is pushed inside the Settings sheet.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] `penta-base` Tags module, tested:
- [x]     - lists Tags alphabetically
- [x]     - finds Tags by prefix
- [x]     - adds Tags, leaving a known one as it is
- [x]     - forgets a Tag
- [x]     - writes and reads `Tags/tags.json` in the shape from the spec, with no `color` meaning Default
- [x] Tasks store, tested:
- [x]     - adding a Tag, creating a Task with Tags and saving an edit add the Tag to the Tags
- [x]     - reading a Task file with an unknown Tag adds it
- [x]     - the prefix lookup reads only the Tags and still finds a Tag no Task carries any more
- [x] The bindings list the Tags
- [x] Settings show a Tags section with "Manage Tags", whose page lists the Tags flat (`a/b` as one row), or "No Tags"
- [x] The Mac Settings window navigates to the page and back (NavigationStack; not seen by eye)
- [x] The iPhone and iPad sheet pushes the page, and "Done" still closes Settings
- [ ] Checked by eye with `make screenshot` (iPhone list and Settings sheet checked; Mac window capture still fails: "could not create image from window")

# 05: Bookmark Details, Tags and Links

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0023, ADR-0018, Bookmarks ADR-0002

**Status:** done

**Blocked by:** 03

**What to build:** Swipe right on a row (or Edit in its context menu, or from the Reader) opens Bookmark Details: a sheet on iPhone, the native layout on iPad and Mac. It shows Cover, Title, Tags, Site, Address, Author, Published, Saved and Excerpt. The Title can be renamed and Tags added and Removed, with suggestions and Tag Colors from the app-wide Tags (`Tags/tags.json`). The Address, Site, Author, Published and Excerpt are shown as found and can't be edited. The actions are Read, Open Page, Add Article (for a Bookmark without one, from the page as it is now), Drop Article (always confirmed; Markup and Reading Progress go with it), and Delete (always confirmed). The Save sheet gains Tags. Rows show their Tags, and the list can be narrowed to a Tag. Deleting a Tag in Settings Removes it from Bookmarks. `penta://bookmarks/<id>` opens Bookmark Details; a Link to a missing Bookmark leaves the list shown.

- [x] Store tests: rename, Tag and Remove a Tag, Tag narrowing, Add Article, Drop Article, Tag Delete reaching Bookmarks
- [x] `AppLinks` opens Bookmark Details (`AppNavigationTests` or similar)
- [x] Checked by eye on mac, ipad and iphone
- [x] `make check` passes

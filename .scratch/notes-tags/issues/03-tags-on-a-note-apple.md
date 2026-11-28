# 03: Tags on a Note (Apple)

Spec: .scratch/notes-tags/spec.md
**ADRs:** ADR-0021, ADR-0023, ADR-0035

**Status:** in-review

**Blocked by:** 01

**What to build:** on the Mac, iPad and iPhone, a Note carries Tags. A Tags row under the Title in the editor adds Tags with the app's Tag picker and its suggestions (creating new Tags too) and Removes them. Each list row shows its Note's Tags as Tag pills in their Tag Colors. A Tag put on a Note appears in Manage Tags and in Tasks' and Bookmarks' suggestions. `#word` in a Body stays plain text.

- [x] `tags` in the front matter: a list in the order added, without duplicates, left out when empty
- [x] Store tests: add and Remove a Tag (invalid Tags refused, `updated` bumped, order kept, no duplicates); an added Tag registered in `Tags/tags.json`; `read` and list rows carry Tags; `discard_if_empty` discards a Note with Tags but empty Title and Body; create takes starting Tags
- [x] UniFFI `Note` and `ListedNote` carry `tags`; bindings round-trip test
- [x] Apple: Tags row in the editor, Tag pills on rows; model tests
- [ ] `make screenshot` checked by eye on mac, ipad and iphone (ipad, iphone done; Mac screen was locked)
- [x] `make check` passes

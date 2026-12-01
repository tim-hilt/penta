# 04: Web: `@tag` narrowing and recently opened Items

Spec: ../spec.md
**ADRs:** ADR-0014, ADR-0023

**Status:** done

**Blocked by:** 01

**What to build:** `@tag` words in the query narrow the results to Items carrying all those Tags; a query of only `@tag`s lists every Item carrying them. While typing an `@` word, the Quick Add Tag suggestions show. An empty query shows the current Context's creation Command, then the recently opened Items, kept per Device by the client where it keeps the chosen Theme.

- [x] Core tests: `@tag` alone, combined with words, several Tags, invalid `@Word` left as text
- [x] Tag suggestions as in Quick Add, picked with arrows and Return/Tab
- [x] Empty query: creation Command of the current Context, then recently opened Items
- [x] Opening an Item records it; the list is per Device and short
- [x] Model tests that opened Items are recorded and passed in
- [x] make check passes

## Comments

- Review: every Item opened is recorded now, wherever it is opened from, not only from the Command Menu. The app records it from the address and from `NotesModel.onOpened`. The model only reads the list.

# 04: Web: `@tag` narrowing and recently opened Items

Spec: ../spec.md
**ADRs:** ADR-0014, ADR-0023

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** `@tag` words in the query narrow the results to Items carrying all those Tags; a query of only `@tag`s lists every Item carrying them. While typing an `@` word, the Quick Add Tag suggestions show. An empty query shows the current Context's creation Command, then the recently opened Items, kept per Device by the client where it keeps the chosen Theme.

- [ ] Core tests: `@tag` alone, combined with words, several Tags, invalid `@Word` left as text
- [ ] Tag suggestions as in Quick Add, picked with arrows and Return/Tab
- [ ] Empty query: creation Command of the current Context, then recently opened Items
- [ ] Opening an Item records it; the list is per Device and short
- [ ] Model tests that opened Items are recorded and passed in
- [ ] make check passes

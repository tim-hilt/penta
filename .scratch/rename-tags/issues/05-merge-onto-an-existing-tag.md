# 05: Merge onto an existing Tag

Spec: ../spec.md
**ADRs:** ADR-0023, ADR-0027, ADR-0036, ADR-0045

**Status:** ready-for-agent

**Blocked by:** 02, 03, 04

**What to build:** Renaming a Tag to the name of an existing Tag first asks "Merge 'wrok' into 'work'?" (Merge or Cancel), on Apple and on the web. Merging leaves one Tag with the existing Tag's Tag Color and the sum of both Relevances. Every Item and every Filter ends up naming that Tag once.

- [ ] `Tags` merges: the target keeps its Tag Color and `updated`, its Relevance becomes the sum of both, and the old name is forgotten.
- [ ] An Item carrying both Tags keeps one, in the place of whichever came first, in Tasks, Notes and Bookmarks.
- [ ] A Group by with both keeps one Group, where the target was. That Group keeps the target's Manual order, with Tasks only in the old Group added at its end in their order.
- [ ] A Query naming both is rewritten word for word, with no simplification.
- [ ] Repeating an interrupted Rename, after the old name came back grey and at 0, merges it into the new Tag and loses nothing.
- [ ] A Sync test: when another Device puts the old Tag on a Task during the merge, that Task keeps the old Tag, grey.
- [ ] Apple asks with a `confirmationDialog` and the web asks in its Rename `<dialog>`, both with model tests.
- [ ] Full `make test-ui` passes, and `make check` passes.

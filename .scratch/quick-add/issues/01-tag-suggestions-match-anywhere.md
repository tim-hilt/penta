# 01: Tag suggestions match anywhere, with a Create row

Spec: .scratch/quick-add/spec.md
**ADRs:** ADR-0014, ADR-0023

**What to build:** The edit sheet's Tag field, on Apple and web, suggests the known Tags that start with the typed text first, then those containing it elsewhere, each group sorted, leaving out Tags the Task already has. A last row "Create Tag 'x'" shows when the typed text is a valid Tag that isn't known and isn't on the Task. An empty query lists every known Tag with no Create row. This replaces the prefix-only lookup, so Quick Add can reuse it.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `penta-base`'s Tags offers a lookup taking a query and Tags to leave out, returning prefix matches then matches anywhere, and whether to offer Create (tested: ordering, leaving out, Create rules, empty query)
- [x] The Tasks store and both bindings expose it in place of the prefix lookup, reading only the Tags file
- [x] The Apple edit sheet's Tag field shows the new order and the Create row; picking Create adds the Tag
- [x] The web edit dialog's Tag field does the same
- [x] Model tests on Apple and web cover the lookup through the model
- [x] `make check` passes

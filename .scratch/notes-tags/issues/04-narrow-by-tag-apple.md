# 04: Narrow by Tag (Apple)

Spec: .scratch/notes-tags/spec.md
**ADRs:** ADR-0035

**Status:** done

**Blocked by:** 03

**What to build:** on Apple devices, a Tag menu in the Notes list's toolbar offers "All Notes" and every Tag a Note carries. It narrows the list to Notes tagged exactly that Tag (`work` doesn't show `work/meetings`). The menu is hidden while no Note carries a Tag. The narrowing drops back to "All Notes" once no Note carries its Tag. A Note created while narrowed starts with that Tag. Search covers all Notes whatever the narrowing, and clearing it shows the narrowed list again.

- [x] Store tests: list narrowed to an exact Tag, newest-changed first; `tags_in_use`
- [x] Bindings expose narrowing and `tags_in_use`
- [x] Apple model tests: narrowing, create while narrowed, back to "All Notes", Search ignoring narrowing
- [x] `make screenshot` checked by eye
- [x] `make check` passes

# 04: Rename rewrites Filters

Spec: ../spec.md
**ADRs:** ADR-0024, ADR-0027, ADR-0045

**Status:** in-review

**Blocked by:** 01

**What to build:** After a Rename, Filters keep matching and grouping the same Tasks:
- Every Query that names the Tag exactly is rewritten to the new name, and the rest of its text stays exactly as typed. Wildcards (`@wr*`), longer names like `work/x` and `@due` are left alone.
- The Tag is renamed in every Group by, in its place, and its Group keeps its Manual order.

- [x] A Query `rename_tag(text, old, new)` rewrites exact `@old` terms only, and the result parses to the expected Query.
- [x] The Tasks store's Rename rewrites each Filter's Query and Group by, and moves the Group's places to the new name.
- [x] A Filter that names neither the Tag nor its Group is not written.
- [x] Repeating the Rename changes nothing more.
- [x] `make check` passes.

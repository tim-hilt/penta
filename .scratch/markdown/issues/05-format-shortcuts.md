# 05: ⌘B, ⌘I and ⌘E toggle Inline formatting

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0028

**Status:** done

**Blocked by:** 01, 02, 03

**What to build:** Core edit **toggle Inline formatting on a range**. ⌘B, ⌘I and ⌘E use it in the Title and Description on Mac, iPad with a keyboard, and web.

- [x] Core tests: wrap, unwrap when already wrapped (markers inside or just outside the range), an empty selection inserts a pair with the caret between, `*` vs `**` not confused
- [x] Apple: the commands in both fields, shown in the Mac menu and the iPad ⌘ overlay
- [x] Web: the same keys in both fields
- [x] `make check` passes

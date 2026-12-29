# 25: Drawing files and colors use our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Everything about Drawings outside the Editor goes through the generated bindings: Image Files, Disk Files, Item IDs, the palette, dark mode colors, Shortcuts and importing images.

**Blocked by:** 16

**Status:** ready-for-agent

- [ ] These functions and their types move; their `uniffi` declarations and mirrors are gone, except types the Editor still shares, which are marked for ticket 26
- [ ] Large Drawings and PNGs cross with no more copies than today
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass

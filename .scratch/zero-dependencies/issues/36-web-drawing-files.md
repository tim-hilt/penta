# 36: Drawing files and colors use our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Everything about Drawings outside the Editor goes through the generated bindings in the web app: Image Files, Disk Files, Item IDs, the palette and dark mode colors.

**Blocked by:** 31

**Status:** ready-for-agent

- [ ] These functions and their types move; their `wasm-bindgen` declarations are gone, except types the Editor still shares, which are marked for ticket 37
- [ ] Large Drawings and PNGs cross with no more copies than today
- [ ] `make check` and `make web-test-browser` pass

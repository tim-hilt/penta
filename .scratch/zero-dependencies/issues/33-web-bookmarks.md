# 33: Bookmarks use our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Saving, reading and marking up Bookmarks in the web app goes through the generated bindings.

**Blocked by:** 31

**Status:** ready-for-agent

- [ ] All of Bookmarks moves, including its images and the Highlight palette; its `wasm-bindgen` declarations and needless `free()` calls are gone
- [ ] The stores' bridge from ticket 31 covers the Bookmark store
- [ ] `make check` and `make web-test-browser` pass

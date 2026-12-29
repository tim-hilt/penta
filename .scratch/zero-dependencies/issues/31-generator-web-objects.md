# 31: Objects on the web: Notes

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** The web backend carries objects. Notes is the first Context to use them.

**Blocked by:** 30

**Status:** ready-for-agent

- [ ] Classes with constructors, static constructors that may throw, methods and getters; objects as arguments and results
- [ ] `free()` works as today, with `FinalizationRegistry` as the fallback; using a freed object or freeing it twice throws a clear error instead of touching memory
- [ ] Calling into an object that is in use further up the stack is an error, never undefined behaviour
- [ ] The test interface covers lifetimes, misuse and throwing constructors
- [ ] The search match type that Notes shares with Bookmarks is declared once
- [ ] All of Notes uses it, and its `wasm-bindgen` declarations are gone
- [ ] Functions still bound by `wasm-bindgen` that take a Note store get it through one small, documented bridge for all stores, which ticket 35 removes
- [ ] `make check` and `make web-test-browser` pass

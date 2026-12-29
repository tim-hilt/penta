# 32: Markdown uses our web bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** Titles, Descriptions and Bodies are parsed and edited through the generated bindings in the web app.

**Blocked by:** 30

**Status:** ready-for-agent

- [ ] All Markdown functions and types, the Item ID functions and the attachment file check move; their `wasm-bindgen` declarations are gone, and needless `free()` calls with them
- [ ] Ranges mean the same as today, also around emoji
- [ ] Parsing a long Body is measured before and after and no slower
- [ ] `make check` and `make web-test-browser` pass

# 19: Markdown uses our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Titles, Descriptions and Bodies are parsed and edited through the generated bindings.

**Blocked by:** 16

**Status:** ready-for-agent

- [ ] All Markdown functions and types, and the Item ID functions, move; their `uniffi` declarations and mirrors are gone
- [ ] Ranges mean the same as today, also around emoji and combining marks
- [ ] Parsing a long Body, the call made on each key press, is measured before and after and no slower
- [ ] `make check`, `make test` and the affected tests of `make test-ios` pass

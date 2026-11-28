# 02: `*` Query, and creating inside a Filter adds its required Tags

Spec: .scratch/lists-and-sort/spec.md
**ADRs:** ADR-0024

**What to build:** User stories 2, 8 and 9. A bare `*` Query matches every Task, with or without Tags. A Task created with "+" inside a Filter gets the Tags its Query requires: the plain `@tag` atoms without Wildcards when the Query is one `&` chain, otherwise none. This works on Apple and the web.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `*` matches Tasks with and without Tags, and combines with other terms
- [x] Required Tags: `@work & !@review` gives `work`; `@a | @b`, `@*x` and `*` give none
- [x] Creating inside a Filter adds its required Tags, on Apple and the web
- [x] `make check` passes

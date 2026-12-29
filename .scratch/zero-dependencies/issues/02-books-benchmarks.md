# 02: Benchmarks for Books and Search

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0017

**What to build:** `make bench` covers Drawings, Tasks and the Command Menu, but not the code whose inflate, XML and Unicode handling is about to be replaced. It gets benchmarks for that, so that "no slower" can be shown.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Measured, best of several runs as in the existing benchmarks: opening a large EPUB, reading the text of all its chapters, a Book Search over it, listing a large Library, and reading a large WebDAV listing
- [ ] The EPUB is generated deterministically and holds real DEFLATE data of realistic size; no large fixture is committed without need
- [ ] `make bench` runs them, and the results are recorded in the performance benchmarks doc
- [ ] `make check` passes

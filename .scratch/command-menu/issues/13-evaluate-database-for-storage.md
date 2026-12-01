# 13: Command Menu query over the bar: evaluate a database for storage

Spec: ../spec.md
**ADRs:** ADR-0017

**Status:** needs-triage

**Blocked by:** None

**What to build:** `make bench` (issue 06) measures a full query over 2,000 Tasks, 2,000 Notes and 500 Bookmarks with Articles at ~230 ms (core, on disk, best of 5, MacBook Air M1) against the 100 ms bar. Evaluate a database (e.g. an index for text search) for storage, or a cheaper scan, and decide.

- [ ] Profile where the time goes (file reads, front-matter parsing, matching)
- [ ] Compare options against the 100 ms bar, with size and memory cost
- [ ] Record the decision (ADR if a database is chosen)

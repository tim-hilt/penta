# 13: Command Menu query over the bar: evaluate a database for storage

Spec: ../spec.md
**ADRs:** ADR-0017

**Status:** done

**Blocked by:** None

**What to build:** `make bench` (issue 06) measures a full query over 2,000 Tasks, 2,000 Notes and 500 Bookmarks with Articles at ~230 ms (core, on disk, best of 5, MacBook Air M1) against the 100 ms bar. Evaluate a database (e.g. an index for text search) for storage, or a cheaper scan, and decide.

- [x] Profile where the time goes (file reads, front-matter parsing, matching)
- [x] Compare options against the 100 ms bar, with size and memory cost
- [x] Record the decision (ADR if a database is chosen)

## Comments

2026-12-25: no database; a cheaper scan is enough. The query went from 241 ms to 74 ms (`make bench`): about 100 ms were spent matching (every char folded through the Unicode tables) and 65 ms reading every Note and Bookmark a second time. The matching now folds only where a match can start, and the lists come from `FolderCache`. No index, so no size or memory cost beyond the rows of the lists.

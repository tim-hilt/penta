# 06: Command Menu benchmark

Spec: ../spec.md
**ADRs:** ADR-0017

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** An ignored `benchmarks::` test, run by `make bench`, measures a full query (all text matches) over 2,000 Tasks, 2,000 Notes and 500 Bookmarks with Articles. The bar is 100 ms on the M1.

- [ ] Benchmark generates its data and reports the time
- [ ] Runs in `make bench` beside the existing ones
- [ ] If over 100 ms: an issue in `.scratch/` to evaluate a database for storage
- [ ] make check passes

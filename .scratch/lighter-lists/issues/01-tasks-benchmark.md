# 01: Tasks benchmark: listing a Filter over 1,000 Tasks

Spec: .scratch/lighter-lists/spec.md
**ADRs:** none

**What to build:** A benchmark that makes the cost of a Tasks screen visible. It runs as an ignored test in release mode, like the Drawing benchmarks `make bench` runs. Over 1,000 generated Task files (some with Subtasks and Blocked by), it measures what a Tasks screen asks for after one change: the Filters with their counts, the Filter's Groups, and each row's Subtasks. It reports the best of several runs. The baseline gives ticket 02 its before figure.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The benchmark generates its Tasks itself; no fixture files are committed
- [ ] It runs from a documented command (a `make bench` target or the performance benchmarks page) and prints the time
- [ ] Baseline numbers are recorded under `## Comments` here and on the performance benchmarks page
- [ ] `make check` passes and doesn't run the benchmark

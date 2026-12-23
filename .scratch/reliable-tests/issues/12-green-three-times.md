# 12: All suites pass three times in a row

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** A red test means a bug. Run everything on the MacBook Air M1 without rerunning failures.

**Blocked by:** 02, 03, 04, 05, 06, 10

**Status:** ready-for-agent

- [ ] `make check`, `make test`, `make test-ios`, `make test-ui SLOW=1`, `make test-ipad` and `make web-test-browser` each pass three times in a row.
- [ ] `make bench` passes.
- [ ] Any failure is noted with its log and screenshot, and fixed or filed in `.scratch/`; the count for that suite then starts again.
- [ ] No test was deleted, retried automatically or given a longer time limit to get there.

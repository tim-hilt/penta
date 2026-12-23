# 13: `theFindBarScrollsToMatchesFarDownGoingAround` fails in a full `make test`

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** Found in issue 12: in 1 of 2 full `make test` runs on the M1 the test failed after 29.9 s: `shows(paragraph: 3999)` and `shows(paragraph: 399)` stayed false for the 10 s poll each (`ArticleTextViewTests.swift:98,100`). `NSTextFinder` searches on a background queue; it probably starves while the rest of the run loads the machine. Alone (4×) and as a suite (3×) it passes. Find the cause; don't lengthen the poll.

**Blocked by:** None

**Status:** needs-triage

- [ ] Cause found and test passes in 3 full `make test` runs in a row.

Log: first failure of the run, `/tmp/g3/test.2.log` line 2781 (not kept).

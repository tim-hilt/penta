# 15: `openingAtASavedPlaceLandsThereAndReportsIt` misses its place

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** Found in issue 12, in a full `make test-ios` on the M1 (iPhone 15 Pro simulator): `ReaderEPUBViewTests.swift:185`: `abs(distance) < 2` failed (once; the suite took 243 s). Find the cause; don't lengthen the limit or retry.

**Blocked by:** None

**Status:** needs-triage

- [ ] Cause found; `make test-ios` passes 3 times in a row.

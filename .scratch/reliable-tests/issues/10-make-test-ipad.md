# 10: One command tests the iPad on iPadOS 26

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** `make test-ipad` runs the unit and UI tests on the iPad Pro 12.9-inch (4th gen) simulator with iPadOS 26, the version the user's iPad runs, and passes. The full suites have not run on iPadOS 26 yet, so expect new findings.

**Blocked by:** 01, 08, 09

**Status:** ready-for-agent

- [ ] `make test-ipad` creates the simulator if needed and names its OS, as the same iPad also exists with iOS 27. It takes `ONLY` for unit and UI tests alike.
- [ ] It stays out of `make check`.
- [ ] `testATypedTaskIsAddedWithoutSwitchingContext`, which failed in its only run on iPadOS 26.4 while waiting for the keyboard, passes; the app is fixed if it is at fault.
- [ ] Every other failure on iPadOS 26 is fixed. One too large for this ticket gets its own, which then blocks 12.
- [ ] A new simulator's slow first launch doesn't fail the first test.
- [ ] `AGENTS.md` names the command in one line.
- [ ] `make check` passes.

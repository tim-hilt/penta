# 06: The HEIC test no longer hangs iOS runs

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** `make test-ios` doesn't stall on `aHEICIsStoredAsJPEG`, which hung for over 60 s in 1 of 8 full runs, probably in the simulator's HEIC decoder. The conversion is the same code on macOS, where the test never failed.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The test is disabled on the iOS simulator, with the reason, and enabled on macOS and on devices.
- [ ] `make test` runs it; `make test-ios` reports it as skipped.
- [ ] `make check` passes.

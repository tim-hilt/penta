# 07: UI tests fail when the app doesn't come up

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** A broken launch is a failure, not a skip. Several UI tests skip when the first screen doesn't appear in time, so a broken app could pass.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] A UI test skips only for the wrong device or OS version, a hardware keyboard, or a slow test without `SLOW=1`.
- [x] Tests that wait for the app's first screen fail if it doesn't appear, including in the shared sidebar helper on an iPad.
- [x] Shown once by launching with the wrong arguments: the tests fail instead of skipping.
- [x] `make check` and `make test-ui` pass, with no new skips.

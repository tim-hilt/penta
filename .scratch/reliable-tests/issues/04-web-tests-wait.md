# 04: Web browser tests wait for what they check

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** `make web-test-browser` doesn't fail on a busy machine. The list lead test waits one frame for a resize observer (failed 1 of 35 runs idle, 5 of 20 under load). The Tag picker and Manage Tags tests check that a dialog is gone before its `close` event is sure to have fired.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The list lead test waits until the lead is measured.
- [ ] The Tag picker and Manage Tags tests wait until the dialog is gone.
- [ ] Each changed test still fails when the behaviour it checks is broken on purpose.
- [ ] `make web-test-browser` passes 50 times in a row with all cores busy.
- [ ] `make check` passes.

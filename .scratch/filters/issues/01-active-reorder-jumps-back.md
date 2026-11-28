# 01: Active reorder jumps back

Spec: .scratch/filters/spec.md
**ADRs:** ADR-0021

**What to build:** Dragging a Task in Active or the Backlog always lands it where it was dropped. On iPhone, a P1 Task at the top of Active jumped back to the top when dragged down. The core orders only by `position`, never by Priority. The suspected cause is Tasks sharing the same `position` (added at the end on two Devices, or old files given a `position` from `order`): no key fits between them, so the moved Task sorts back by Item ID. Confirm the cause before fixing.

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] A failing test reproduces the jump first (core, or the Apple model if the cause is there)
- [x] Moving a Task before or after Tasks that share a `position` lands it exactly where dropped, in Active and the Backlog, Subtasks included
- [x] A move still rewrites as few files as possible; if Tasks must be spread apart, that is documented in ADR-0021's Consequences
- [x] If the cause turns out to be elsewhere (e.g. the Apple model's row indices), it is fixed there and the finding is noted in this ticket's Comments
- [ ] Checked on iPhone with `make screenshot SCREEN=tasks` or a UI test dragging a Task down

## Comments

Cause confirmed in the core: `position_before`/`position_below` took the midpoint of neighbours sharing a `position`, which is that same key, so the moved Task sorted back by Item ID. Fixed with `place` in `crates/tasks/src/store.rs`: Tasks sharing the key from the drop on are spread below the next key (ADR-0021 updated). The same fix covers `create_subtask`. Not checked on iPhone (screenshot/UI test not run).

Review: a UI test can't check it. XCUITest's long press opens the row's context menu, and a slow drag down then lands on its "Reject"; dragging up reorders fine. Left for a human to drag the P1 Task down on an iPhone. If a real drag down also slides onto the menu, that is its own bug.

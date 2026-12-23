# 03: Large Selections stay within a frame

Spec: .scratch/reliable-tests/spec.md
**ADRs:** Drawings ADR-0006

**What to build:** Box-selecting, moving, resizing and rotating thousands of Elements is smooth again. Steps take 22 to 32 ms against a budget of 8.3 ms, since `fd689d8b` (align and distribute). The probable cause: the properties, read after every event, build every unit of the Selection only to count them. `make bench` also reports every miss instead of stopping at the first.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] A profile before the change confirms the cause, or names the real one; it is noted under Comments.
- [x] Counting units builds none, and stops at three. What forms a unit is defined once, for counting and for arranging.
- [x] Tests through the `Editor` pin when Align and Distribute are offered: single Elements, groups, nested groups, one selected group, labels, locked Elements, a group being edited. They pass before and after the change.
- [x] Both failing Drawing benchmarks pass on the MacBook Air M1, with their budgets unchanged.
- [x] `make bench` runs the benchmarks of every Context and exits with an error at the end if any failed. The Command Menu query stays a reported miss that doesn't fail (`.scratch/command-menu/issues/13`).
- [x] The performance document has the new numbers.
- [x] `make check` passes.

## Comments

Profile (release, MacBook Air M1): with `Editor::arranged_units` stubbed to 0, box-select drops from 36 ms to 4.9 ms and move/resize/rotate steps from 30-34 ms to 5-6 ms. So the cause was the unit count in `Editor::properties`, as suspected.

Fix: `align::unit_count` builds no units and stops at three; `UnitKeys` is the one definition of what forms a unit, used by counting and arranging. After: box-select 4.6 ms, move 4.2, resize 6.7, rotate 5.7 ms. `make bench` still reports the Command Menu query as a miss without failing.

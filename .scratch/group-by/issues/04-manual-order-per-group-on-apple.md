# 04: Each Group in its own Manual order (core and Apple)

Spec: .scratch/group-by/spec.md
**ADRs:** ADR-0024, ADR-0025, ADR-0027

**What to build:** User stories 21–30 and 33 on Apple. In a Grouped Filter, the user drags a Task within its Group or among the Tasks without a Group. The drag changes only that Group's order. Drags across Groups are impossible.

- **File:** a place in a Group is stored as `<tag> <task-id> <position>`. Places among the Tasks without a Group keep the form `<task-id> <position>`.
- **Moving:** moving a Task in a Filter also takes the Group. A `task` or `before` that the Group doesn't show is `NotFound`. Today's Sort rules apply within the Group: a drop among Tasks of the same Priority keeps the Sort. Any other drop turns the whole Filter Manual and gives every Task in every Group its shown place, in one write.
- **Switching Sort:** the Manual-from-Priority case of setting the Sort writes places for every Group.
- **Seeding:** when Group by is set or a Tag is added to it, the same write gives the new Groups the order the Filter showed before.
- **Dropping:** places of Tasks no longer in a Group, and of Groups no longer in Group by, are dropped whenever the Filter's file is written.

**Blocked by:** 01, 03

**Status:** done

- [x] A drag in one Group leaves the same Task's place in its other Groups unchanged
- [x] Drags among the Tasks without a Group work
- [x] New Groups start in the previous order; a Tag taken out and added back starts over
- [x] Revert puts a Task back at its old place in each Group
- [x] Sorted Filters keep or drop their Sort as described
- [x] The Apple app offers no drop target outside the dragged row's Group

# 03: Group by: set it and see Groups (core and Apple)

Spec: .scratch/group-by/spec.md
**ADRs:** ADR-0023, ADR-0024, ADR-0025, ADR-0027

**What to build:** User stories 1–3, 5–20, 31–34 and 37 on Apple. In the Filter editor, the user types `@work @private` into a Group-by field below the Query. The Filter then shows the Tasks carrying none of those Tags first, without a heading, followed by one native Section per Tag, in the typed order. Each Section is headed by the Tag name in its Tag Color and shows even when empty.

- **File:** the scalar `group-by` holds the Tags, separated by spaces, without `@`. It is absent when there is no Group by, and it merges like `sort`.
- **Editing:** creating and editing a Filter take the Group-by text as typed. The core refuses an unknown Tag, a Wildcard or text that isn't a Tag, before saving anything, and drops repeats. A check-without-saving call gives the editor its inline reason, as the Query check does. Clearing the field removes Group by.
- **Groups:** each Task, Subtasks included, is placed by its own Tags. A Task can be in several Groups. Within a Group, Tasks follow the Filter's order and Sort as today, and siblings keep their Subtask order.
- **Drags:** in a Grouped Filter, drags are off until ticket 04. Filters without Group by drag as before.
- **Quick Add:** unchanged. A new Task gets the Tags the Query requires.

**Blocked by:** 02

**Status:** done

- [x] Groups come in Group-by order, after the Tasks without a Group; empty Groups keep their heading
- [x] A Task with two Group-by Tags shows in both Groups; Closing it from one Group removes it from both, and Revert brings it back to both
- [x] Sort applies within each Group
- [x] An unknown Tag, a Wildcard and invalid text are refused inline with nothing saved; a Tag listed twice is kept once
- [x] The Filters list shows no Group by
- [x] Core tests in the Filters module; one UI test for the headings, including an empty one

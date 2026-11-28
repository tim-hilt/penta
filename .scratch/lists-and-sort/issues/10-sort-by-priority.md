# 10: Sort by Priority (core and Apple)

Spec: .scratch/lists-and-sort/spec.md
**ADRs:** ADR-0024, ADR-0025

**What to build:** User stories 17–33, 35–37 and 41 on Apple.

- **File:** a Filter's file gets the scalar `sort` (`manual` or absent, `priority ascending` (P1 first, the default) or `priority descending`). It merges like any field, the newer `updated` winning; an unknown value is kept and read as Manual.
- **Order:** Sorted Filters order every row by its own Priority, ties in Manual order, then siblings refilled in Subtask order.
- **Drags:** a drag within the Task's Priority group keeps the Sort. A drag across groups writes places for the order shown, with the drop applied, and switches to Manual, in one write.
- **Picking a Sort key:** picking Manual saves the order shown as places; picking Priority clears `places`.
- **Menu:** a native Sort menu in the Filter's toolbar, with the keys (from the core's Sort variants) and a Direction section that is hidden for Manual.

**Blocked by:** 06, 09

**Status:** done

- [x] Both Directions sort by Priority; reversing flips only the groups
- [x] New, newly matching and re-prioritised Tasks take their sorted place
- [x] Drags and picking keys behave as described; a Sort never writes a Task file
- [x] Sibling Subtasks keep their Subtask order when Sorted
- [x] The `sort` scalar merges by the newer `updated`; an unknown value reads as Manual and survives a write
- [x] Check the menu by eye with `make screenshot SCREEN=tasks`
- [x] `make check` passes

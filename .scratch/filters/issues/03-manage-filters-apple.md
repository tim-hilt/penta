# 03: Manage Filters (Apple)

Spec: .scratch/filters/spec.md
**ADRs:** ADR-0024

**What to build:** In the Filters list, the user edits a Filter's Title and Query, Deletes a Filter after a confirmation (no Task changes), and reorders Filters by dragging. Each Filter shows how many Active Tasks it matches. With no Filters, the list says so and offers to create one. A Filter matching nothing says no Active Tasks match. A Filter whose stored Query no longer parses (hand edit, a newer Device) is marked with its error, matches nothing and can be edited.

**Blocked by:** 02

**Status:** done

- [x] Tasks store, tested: edit Title and Query (same refusals as create), move a Filter before another or to the end, Delete a Filter leaving every Task file untouched, match counts, a Filter with an unparsable stored Query listed with its error
- [x] Bindings expose these
- [x] Apple: edit sheet; swipe-to-Delete (contextMenu on the Mac) confirmed with a confirmation dialog; `onMove` in the Filters list; counts; both empty states
- [x] Model tests cover edit, Delete, reorder and counts
- [x] Checked by eye with `make screenshot`

_Note: checked by eye on iPhone only (`SCREEN=filters`); swipe, drag and the dialog are not exercised by screenshot. Mac screenshots fail here as in 02._

# 04: Custom Theme editor and store (web)

Spec: ../spec.md
**ADRs:** ADR-0038

**Status:** in-review

**Blocked by:** 02

**What to build:** A '+' card creates a Custom Theme as a copy of the selected Theme (named '<Name> copy'); provided Themes offer Duplicate. The editor has a name field, four colour inputs, both variants previewed side by side, live apply, Done and Cancel. Custom Themes can be deleted; provided ones cannot. Stored locally.

- [x] Create, edit, Done, Cancel (reverts), Duplicate and Delete work
- [x] Names are trimmed, non-empty, and get a ' 2' suffix on a clash with a provided or custom name
- [x] No contrast ratio is shown
- [x] Deleting the applied Theme falls back to Excalidraw silently
- [x] Custom Themes survive a reload

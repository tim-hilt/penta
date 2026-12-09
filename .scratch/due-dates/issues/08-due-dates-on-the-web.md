# 08: Due dates on the web

Spec: .scratch/due-dates/spec.md
**ADRs:** ADR-0014, ADR-0016

**What to build:** The web client carries the Due date through its hand-written wasm bindings: native date and time inputs in the sheet, the Tags row with the Due date right-aligned and coloured as on Apple, `due` in Queries and Sort by Due date. No notifications. Report the `.wasm` growth (raw and `gzip -9`).

**Blocked by:** 01, 03, 04

**Status:** in-review

- [x] Set, change and clear a Due date and time in the sheet
- [x] Row shows the date right-aligned in red, green or violet
- [x] Queries and Sort match the Apple client
- [x] Model tests in `TasksModel.test.ts`; `.wasm` growth reported

`.wasm` growth for all of Due dates (from before 01 to now): +10,352 B raw (1,674,209 → 1,684,561), +6,176 B `gzip -9` (570,963 → 577,139).

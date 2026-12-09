# 01: Set a Due date in the Task sheet

Spec: .scratch/due-dates/spec.md
**ADRs:** ADR-0014, ADR-0017, ADR-0021, ADR-0022

**What to build:** The tracer. A Task has an optional Due date and Due time. The user sets, changes and clears them in the Task sheet (native date picker, Time toggle, clear button) and in the phone properties sheet, and sees the date as plain text in the row after a restart. A time without a date is refused; clearing the date clears the time. The value is one optional front-matter key: older files stay valid, a key a reader doesn't know survives a write, and two Devices' edits merge to the later write with date and time together. One `updated` History entry per change. Create and create Subtask accept it. Exposed in the UniFFI and wasm bindings.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] Set, change and clear a Due date and Due time in the sheet on Mac, iPad and iPhone; the phone properties sheet has the same row (the Task sheet's row is the same on every Device; there is no separate phone sheet)
- [x] A time without a date is refused; clearing the date clears the time
- [x] Files without the key still load; an unknown front-matter key survives a write
- [x] Two Devices editing the Due date merge to the later write, date and time together
- [x] One History entry per change (ADR-0026 removed the History: one write, one `updated` bump per change)
- [x] A model test that the sheets pass the Due date to the store; a UI test for the picker row

# 04: Quick Tags on the web

Spec: .scratch/quick-properties/spec.md
**ADRs:** ADR-0001, ADR-0023, ADR-0027

**What to build:** In the web app, "Tags…" in a row's menu opens a quick Tag dialog. One click on a Tag adds it to the Task, or removes it if checked, and closes the dialog. Creating a Tag from search adds it and closes the dialog. Cancel or Esc changes nothing. A Task that no longer matches the Filter's Query leaves the list, and a Task in a Grouped Filter moves to its new Groups. This works on Filter rows and on Subtask rows in the edit dialog.

**Blocked by:** 02

**Status:** done

- [x] `TasksModel.toggleTag(task, tag)` adds the Tag if the Task lacks it and removes it otherwise. It works on the Task as saved now and leaves every other field and the dialog stack's state alone. A new Tag joins the known Tags, and an invalid Tag saves nothing and returns false
- [x] The pick-tags dialog gains a single-toggle mode with no Done button. The edit dialog's Tags field keeps the multi-select mode
- [x] The row menu reads: Priority palette, "Tags…", divider, Reject, on Filter rows and Subtask rows
- [x] Vitest: add, remove, new Tag known, invalid Tag refused, no write when unchanged, Task leaves the Filter, Task changes Group, Subtask changed while the Parent's dialog is open
- [x] Checked by eye with the playwright-cli skill against the dev server

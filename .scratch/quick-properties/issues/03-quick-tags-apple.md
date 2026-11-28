# 03: Quick Tags on Apple

Spec: .scratch/quick-properties/spec.md
**ADRs:** ADR-0001, ADR-0023, ADR-0027

**What to build:** On Apple devices, "Tags…" in a row's context menu opens a quick Tag picker. On iPhone and iPad, a leading swipe with a "Tags" action opens it too, and a full swipe opens it straight away. One tap on a Tag adds it to the Task, or removes it if checked, and closes the picker. Creating a Tag from search adds it and closes the picker. Cancel or swiping down changes nothing. A Task that no longer matches the Filter's Query leaves with an animation, and a Task in a Grouped Filter moves to its new Groups. This works on Filter rows and on Subtask rows in a Parent's sheet.

**Blocked by:** 01

**Status:** done

- [x] `TasksModel.toggleTag(task, tag)` adds the Tag if the Task lacks it and removes it otherwise. It works on the Task as saved now and leaves every other field and the edit stack's state alone. A new Tag joins the known Tags, and an invalid Tag saves nothing and returns false
- [x] `TagPicker` gains a single-toggle mode with no Done button: a tap on a Tag, or creating one, applies that single change and closes the picker. The Task sheet's Tags row keeps the multi-select mode
- [x] The quick picker opens as a sheet at the large detent on iPhone and as a regular sheet on iPad and the Mac. From a Subtask row it opens on top of the Task sheet
- [x] The menu reads: Priority palette, "Tags…", divider, Reject
- [x] A leading `swipeActions` "Tags" on iOS and iPadOS, with full swipe allowed. The trailing Reject swipe is unchanged. A row whose Done is pending has no leading swipe
- [x] A row leaving the Filter or changing Group is animated
- [x] Swift Testing: add, remove, new Tag known, invalid Tag refused, no write when unchanged, Task leaves the Filter, Task changes Group, Subtask changed while the Parent's form is open
- [x] UI test: toggle a Tag through "Tags…". The leading swipe is checked by a human on a device
  - Green on the iPhone simulator, with a second test creating a Tag from search. Searching from a Subtask row (a sheet over a sheet) aborts: `.scratch/tag-search-over-sheet-aborts.md`.

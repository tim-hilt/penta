# 03: Apple: creating Filters

Spec: .scratch/filter-navigation/spec.md
**ADRs:** ADR-0024

**What to build:** A Filter can be created from a "+" in the Filters list's toolbar, the "+" on the sidebar's Tasks section (`sectionActions`, on hover or while Tasks is selected), "New Filter…" in every Filter row's context menu (sidebar and Filters list, beside Edit and Delete), and File › New Filter (⇧⌘N) on Mac and iPad, greyed out unless Tasks is the selected Context. Once saved, the new Filter is selected (pushed on iPhone), at the end of the order. Spec stories 5–6, 21, 28–33.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] One Tasks model action opens the Filter sheet; every entry point calls it
- [ ] Toolbar "+" on the Filters list; empty state offers creating one
- [ ] `sectionActions` "+" on the sidebar's Tasks section
- [ ] Context menu of Filter rows (sidebar and Filters list): New Filter…, Edit, Delete
- [ ] File › New Filter ⇧⌘N, after New, disabled outside Tasks
- [ ] Saving selects the new Filter (pushed on iPhone); `TasksModelTests` cover it
- [ ] A UI test creates a Filter from the toolbar "+" and lands on it

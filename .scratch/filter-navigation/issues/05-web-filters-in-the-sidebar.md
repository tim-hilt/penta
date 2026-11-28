# 05: Web: Filters in the sidebar, and creating them

Spec: .scratch/filter-navigation/spec.md
**ADRs:** ADR-0025

**What to build:** At wide widths the Contexts sidebar gains a foldable Tasks section, unfolded at every load: a "Filters" row, then every Filter in order with its count (none at 0), and a "+" shown on hover or while Tasks is selected. A Filter row's menu (right click, long press), in the sidebar and in the Filters list, offers "New Filter…", Edit and Delete. A toolbar "+" on the Filters list creates one too. Once saved, the new Filter is selected. No keyboard shortcut. At phone widths 04's layout stays. Spec stories 5, 39, 41, 46–47.

**Blocked by:** 04

**Status:** ready-for-agent

- [ ] Sidebar Tasks section with "Filters" row, Filters in order, counts (none at 0), fold toggle starting unfolded
- [ ] "+" on hover or while Tasks is selected; toolbar "+" on the Filters list
- [ ] Row menu: New Filter…, Edit, Delete
- [ ] Saving selects the new Filter; model test covers it
- [ ] Browser tests: the section lists Filters with counts and folds; New Filter from the "+" selects it

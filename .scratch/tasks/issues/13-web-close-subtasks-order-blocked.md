# 13: Web: Done/Reject/Revert, Subtasks, order, Blocked by

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0014, ADR-0016, ADR-0021, ADR-0022

**What to build:** The web app gains the remaining flows of the Apple app: the circle marks Tasks Done, Reject is in the context menu, a toast offers Revert, and pending Closes are committed when the page is hidden. It also gets Subtasks (indented, collapsible, struck through when Closed), drag to reorder and move, and Blocked by.

**Blocked by:** 07, 08, 12

**Status:** done

- [x] Done, Reject and Revert work as on Apple, with a pending Close committed when the page is hidden
- [x] Subtasks, reorder and move, and Blocked by work as on Apple
- [x] The `.wasm` growth is reported, raw and `gzip -9`, as in ADR-0016

Wasm growth (`make web-wasm`, `bun run build`, before and after): 947,471 to 961,054 bytes (+13,583, +1.4 %); 336,138 to 339,978 bytes with `gzip -9` (+3,840, +1.1 %).

Notes: drag and drop is mouse-only (touch keeps long press for the menu); touch can move a Subtask to the top level via "Make Top-Level" in the menu. Layout not checked by screenshot (`make screenshot DEVICE=web` showed no Tasks screen).

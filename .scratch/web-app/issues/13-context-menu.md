# 13: Context menu

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0006

**Blocked by:** 12

**Status:** done

**What to build:** A long-press with a finger or a right-click with the selection Tool opens the app's own Context menu: on an Element (selecting it first) cut, copy, paste, duplicate, group, ungroup, arrange and delete; on empty Canvas, paste and select all, keeping the Selection. Paste puts the Elements where it was opened. The browser's own menu never appears on the Canvas.

- [x] DOM menu with the actions of the Swift `CanvasContextMenu`, keyboard accessible and labelled
- [x] Browser context menu suppressed on the Canvas
- [x] Node tests ported from `ContextMenuTests` where they test the client

# Handoff: drop a Task onto another on Apple (option 1)

**ADRs:** ADR-0025, ADR-0037

## Goal

In a Filter's list on macOS 27, iOS 27 and iPadOS 26, dropping a Task onto another row of its Group makes it that row's Subtask. Dropping between rows still reorders. This matches the web (commit `cea4b54`).

## Done already

- Core: `Tasks::make_subtask_in_filter(filter, group, task, parent)` handles all of it. It sets the Parent, puts the Task last among the Parent's Subtasks, and in a Manual Filter moves the row just below the Parent and its Subtasks. It refuses a drop onto the Task itself or one of its own Subtasks.
- Swift: `TasksModel.dropOnto(_:parent:in:)` calls the core. It is tested and not yet wired to the view.
- Reference behaviour: `web/src/tasks/RowDrag.ts`.
  - Top quarter of a row: drop before it.
  - Middle half: drop onto it.
  - Bottom quarter: drop before the next row, or at the end of the Group if the row is the last one.
  - A drop on the dragged row, or on a row of another Group, does nothing.
- UI test `testATaskDraggedBetweenRowsOnlyMoves` (`apple/pentaUITests/TasksUITests.swift`) guards reordering. A press of 0.5 s starts the drag; 1 s opens the context menu instead.

## Why not `List`

Neither the native reorder (`onMove`, or `reorderable` + `reorderContainer` on 27) nor a per-row `dropDestination` can drop onto a row in `List`. A drag inside a `List` reorders and never reaches a row's drop target; this is also known from iOS 16 on. The native 27 API in a `LazyVStack` crashed on lift (`DragContainerStorage.payload(for:)` precondition, with `dragContainer(for: String.self, itemID: \.self)`), and iPadOS 26 doesn't have it. So the drag is built from the plain drag and drop API that exists on iOS 26 and macOS 27.

## Plan

`TaskListView` in `apple/penta/Tasks/TasksView.swift`:

1. **Container**: replace `List` with `ScrollView { LazyVStack(spacing: 0, pinnedViews: []) }`. Keep one `ForEach` over `model.groups` with a heading per Tag and the rows below it.
2. **Rebuild what `List` gave for free**, and check it by eye against `make screenshot DEVICE=… SCREEN=tasks|grouped`:
   - row insets and height,
   - a divider between rows, none above a Group's first row,
   - the heading style of a Group's Tag (`group-<tag>` identifier),
   - row highlight on tap.
   - Keep `.contentShape(Rectangle())`, `onTapGesture`, `taskQuickActions` and the toast as they are.
3. **Swipe actions**: `swipeActions` only works in `List` before 27. Reject and Tags are both in the context menu already, so drop the swipes. Or keep them behind `if #available(iOS 27, *)` if they work in a stack there; check this, don't assume.
4. **Drag source**: `.draggable(task.id)` on each row; a `String` is enough. Keep `contextMenu`. On iOS a short long press then a move lifts the row; a longer still press shows the menu, as today. On macOS the mouse drags and a right click opens the menu.
5. **Drop target**: `.onDrop(of: [.text], delegate: RowDropDelegate(...))` on each row. Use a `DropDelegate` rather than `dropDestination`, because `dropUpdated(info:)` reports the hover location live, which the marker needs.
   - Zone from `info.location.y / rowHeight`: below 0.25 is before, above 0.75 is after, anything else is onto.
   - Remember the dragged ID in the view state on drag start. The item provider loads asynchronously and is only needed as a fallback.
   - Refuse (`validateDrop` returns false) when the dragged Task is the row itself or isn't in this row's Group.
6. **Marker**: an accent line above or below the row for before and after, and an accent outline for onto (as the web's `drop-before`, `drop-after` and `drop-onto`). Clear it in `dropExited` and when the drop is performed.
7. **Model**: add back `move(_ id: String, before: String?, in tag: String?)` (removed as unused, see `cea4b54`'s parent diff). Map the zones as follows:
   - before → `move(id, before: row)`,
   - after → `move(id, before: nextRowInGroup)`, or `nil` for the end of the Group,
   - onto → `dropOnto`.
   - Put this mapping in a pure function and unit-test it in `TasksModelTests` (test-driven development).
8. **Drops off the rows**: a drop below the last row, or on a heading, moves the Task to the end of its Group, as on the web. Put an `onDrop` on the space below the list.
9. **Animation**: wrap model calls in `withAnimation` so that rows slide. This replaces the native reorder animation we lose.

## Risks to check first (spike before step 2)

- **Autoscroll**: does a drag near the top or bottom edge scroll a SwiftUI `ScrollView` on iOS 26 and macOS? `List` did. If it doesn't, a long list can't be reordered end to end.
- **Context menu and drag on the same row** on iPadOS 26: does a lift still turn into a drag, rather than a menu that stays open?
- **Performance**: `LazyVStack` with a few hundred rows; keep row views cheap.

## Tests

- Unit: the zone-to-action mapping, and the model's `move` by ID.
- UI (`TasksUITests`):
  - drop "Reply to Anna's email" onto "Book the dentist"; its row then shows the Parent marker "Book the dentist".
  - The existing between-rows test must keep passing.
  - Rows are no longer `cells`. Give each row `.accessibilityElement(children: .contain)` and an identifier such as `task-row`, and query by that.
  - Run on iPhone 15 Pro (iOS 27) and on the iOS 26.4 runtime (`iPad Pro 26` simulator) to cover iPadOS 26.
- Watching a drag: `xcrun simctl io <udid> screenshot` in a loop of about 0.2 s while the UI test runs shows the frames. A screenshot taken inside the test runner can't be written to `/tmp`.

## Out of scope

- Making a Subtask top-level again.
- Drop-onto in a sheet's Subtasks section (`SubtasksSection.swift` keeps its `List` and `onMove`).
- Touch drag on the web.

## Done when

The UI tests above pass on iOS 27 and 26, screenshots look like the list today, `make check` is green, and the commit is `feature: drop a Task onto another to make it a Subtask (Apple)`.

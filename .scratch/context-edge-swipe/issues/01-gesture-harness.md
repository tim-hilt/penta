# 01: Gesture harness, and whether rows wait for an edge swipe

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** ADR-0039

**What to build:** A hosted test harness that sends synthesized touch sequences (start point, path, timing) into the iPhone window and reports what resulted: the Context in front, the screen shown, any row action revealed. It is the spec's one new seam. With a throwaway edge recognizer on the tab controller, it answers the question the rest depends on: do the List's swipe actions (Notes, Bookmarks, Filters list) and SwiftUI's swipe-actions container on a Filter (iOS 27) wait for an edge recognizer that is required to fail first? If one doesn't, find how to make it (match its recognizer by its view, not its private type) or report. Record the answer under `## Answer`. The throwaway recognizer is not merged.

**Blocked by:** None (can start immediately)

**Status:** in-review

- [x] The harness runs today's cases green: a mid-screen swipe off the rows switches Context, a mid-row swipe in Notes reveals Delete, a left-edge swipe on a Filter goes back
- [x] Answer recorded for the List rows and the Filter's rows: waits yes/no, and how it was made to
- [x] `make check` passes

## Answer

Harness: `apple/pkmTests/GestureHarness.swift` (window, outcome) over `TouchSynthesizer.swift` (private `UITouch`/`UIEvent` setters plus an IOHID digitizer event, edge flag on touches within 20 pt of a side). It reaches UIKit: lists, navigation, edge pans. SwiftUI's own gestures (the Filter's rows) ignore its touches, so the Filter was probed with a throwaway edge recognizer in the app and XCUITest (real touches, 4 pt from the right edge).

Edge recognizer `UIScreenEdgePanGestureRecognizer`, its delegate answering `shouldBeRequiredToFailBy`:

| Rows | Waits for the edge? | How |
|---|---|---|
| List: Notes, Bookmarks, Filters list | Yes | `other is UIPanGestureRecognizer \|\| other.view is UIScrollView` |
| Filter (SwiftUI swipe-actions container, iOS 27) | No by that rule (Reject revealed, edge never began) | Yes by view: `other.view` inside the tab controller's view, not an ancestor of it and not the tab view itself. Matched by view, not type |

Mid-row swipes still reveal the action at once in all four (the edge fails as soon as the touch isn't at the edge). Needs the delegate to also return true from `shouldReceive` and `gestureRecognizerShouldBegin` for the edge recognizers: `UIScreenEdgePanGestureRecognizer` is a `UIPanGestureRecognizer`, so today's `gestureRecognizerShouldBegin` (rows only in Drawings and Books) would refuse it. A Filter isn't a first screen, so `shouldReceive` must pass it too.

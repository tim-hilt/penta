# 01: Gesture harness, and whether rows wait for an edge swipe

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** ADR-0039

**What to build:** A hosted test harness that sends synthesized touch sequences (start point, path, timing) into the iPhone window and reports what resulted: the Context in front, the screen shown, any row action revealed. It is the spec's one new seam. With a throwaway edge recognizer on the tab controller, it answers the question the rest depends on: do the List's swipe actions (Notes, Bookmarks, Filters list) and SwiftUI's swipe-actions container on a Filter (iOS 27) wait for an edge recognizer that is required to fail first? If one doesn't, find how to make it (match its recognizer by its view, not its private type) or report. Record the answer under `## Answer`. The throwaway recognizer is not merged.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The harness runs today's cases green: a mid-screen swipe off the rows switches Context, a mid-row swipe in Notes reveals Delete, a left-edge swipe on a Filter goes back
- [ ] Answer recorded for the List rows and the Filter's rows: waits yes/no, and how it was made to
- [ ] `make check` passes

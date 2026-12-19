# 07: Turn on multiple Windows

Spec: .scratch/multiple-windows/spec.md
**ADRs:** ADR-0046, ADR-0039

**What to build:** The user can open more Windows on Mac and iPad, each a complete app with its own Context, lists and open Item:
- On Mac, the single window becomes a window group: File → New Window and ⌘N.
- On iPad, the app declares multiple scenes.
- A new Window opens on the Context of the Window in front, with no Item open.
- Mac Windows are titled by their open Item, else their Context.
- The first launch keeps its 1280 × 800 pt Window; macOS places and sizes later Windows.
- Windows can merge into tabs, and the app keeps running when its last Window closes.
- A relaunch on Mac opens one Window on the last Context, since restoration is off. iPadOS restores its Windows itself.
- iPhone is unchanged.

Until 08 lands, the same Item can be open in two Windows.

**Blocked by:** 02, 03, 04, 05, 06

**Status:** in-review

- [ ] Mac UI test: open a second Window, switch its Context, and the first Window keeps its own.
- [x] A new Window shows the Context of the Window in front.
- [x] Closing the last Mac Window leaves the app running; clicking the Dock icon opens a Window.
- [x] A Mac relaunch opens one Window on the last Context used, with no Item open.
- [x] Mac Window titles follow the open Item or the Context.
- [x] `MainWindowFrameTests` still holds: 1280 × 800 pt on first launch, the saved frame later.
- [x] Each Window has its own undo history.
- [x] Code comments that still describe "the single window" are updated.
- [x] iPhone behaves as before; the full `make test-ui` and `make check` pass.

Review: the Mac UI test builds (`pentaUITests` now compiles for macOS) but did not run here: XCUITest saw no windows of the app in this session. Run it on a Mac before closing this issue.

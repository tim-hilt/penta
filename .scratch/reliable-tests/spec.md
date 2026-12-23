# Reliable tests, and the bugs they found

Status: ready-for-agent
**ADRs:** ADR-0039, ADR-0012; Drawings ADR-0006

## Problem Statement

A failing test run doesn't tell the developer whether the app is broken. Some tests fail now and then, some always fail on the iPad, and both hide real bugs. The baseline of 2026-12-23 (on `b151bad8`) found:

**Bugs in the app**

1. **The app crashes on the iPad while scrolling a PDF Book.** Two crash reports (iPad Pro 3rd gen, iPadOS 26.7.3) show SwiftUI trapping on a missing environment object while UIKit lays out a header or footer of the tab sidebar, after a safe-area change. No test covers it.
2. **A Context Swipe can freeze halfway between two Contexts** (iPhone). It stayed there for over 5 s, until the test ended.
3. **Box-selecting, moving, resizing and rotating thousands of Elements misses the frame budget** of 8.3 ms: about 22 ms per box-select step and 30 ms per move, resize or rotate step. Slow since `fd689d8b` (align and distribute).

**Flaky tests**

| Test | Failed | Cause |
| --- | --- | --- |
| `ContextSwipeUITests.testAScrolledListIsStillScrolledAfterSwipingAwayAndBack` | 2 of 21 | Bug 2 in one failure; the other left no screenshot |
| `DescriptionField` "hangs a list item's wrapped lines after its lead" (web) | 1 of 35 idle, 5 of 20 under load | Waits one frame for a resize observer |
| WebDAV tests against `rclone` (two different ones) | 2 of 160 | Not proven; probably another process takes the port between choosing and serving it |
| `StoredImageTests.aHEICIsStoredAsJPEG` (iOS simulator) | 1 of 8 | Hangs for over 60 s; probably the simulator's HEIC decoder |
| `BookmarksUITests.testAFullSwipeDeletesABookmarkAfterAsking` (iPad) | 2 of 7 | Expects the dialog above or below the row; it may sit beside the row's text |
| `VideoUITests.testTappingAVideoPlaysItFullScreen` (iPad) | 4 of 6 | The Task's sheet closes instead; the test's swipe or tap probably misses the sheet |

The Tag picker and Manage Tags browser tests never failed, but check that a dialog is gone before its `close` event is sure to have fired.

**Tests that always fail on the iPad**, where the app itself is right: all of `GestureHarnessTests`, seven `GalleryFlowUITests`, three Tag chip tests, the Photos picker test, the Books delete test and the Dark Pages test.

**Gaps in the setup:** no `make` target tests an iPad or iPadOS 26. `make bench` stops at the first Context that misses its target. Several UI tests skip, rather than fail, when the app doesn't come up.

## Solution

- Fix the three bugs.
- Every test waits for what it checks, and knows which devices it is for.
- One command tests the iPad on iPadOS 26.
- No failing test is deleted: each covers behaviour worth keeping.

## User Stories

### The app

1. As a reader on an iPad, I want to scroll a PDF without the app crashing, so that I can read.
2. As a reader on an iPad, I want Immersive Mode to come and go without a crash, so that I can use the whole screen.
3. As an iPad user, I want the Command Menu field in the sidebar to keep working, so that I can search from there.
4. As an iPhone user, I want every Context Swipe to end on a Context, so that the app never sticks between two.
5. As an iPhone user, I want the tab bar to work after any Context Swipe, so that I never have to restart the app.
6. As an iPhone user, I want a list to be scrolled as I left it when I swipe away and back, so that I keep my place.
7. As an iPhone user, I want a Context Swipe that the system interrupts to settle, so that a call or a hitch doesn't freeze the app.
8. As a sketcher, I want box-selecting thousands of Elements to stay smooth, so that large Drawings are usable.
9. As a sketcher, I want moving, resizing and rotating a large Selection to stay smooth, so that I can rearrange a Drawing.
10. As a sketcher, I want Align and Distribute offered exactly when they are today, so that the speed-up changes nothing I see.

### The developer

11. As a developer, I want a red test to mean a bug, so that I look into it instead of running it again.
12. As a developer, I want tests to wait for a condition and not for a fixed time, so that a busy machine doesn't fail them.
13. As a developer, I want each WebDAV test to talk to its own server, so that tests running side by side don't disturb each other.
14. As a developer, I want HEIC conversion tested where the decoder is reliable, so that a hang doesn't cost a whole iOS run.
15. As a developer, I want iPhone-only tests skipped on an iPad with a reason, so that they don't show up as failures.
16. As a developer, I want UI tests for both devices to find tabs, keys and dialogs on both, so that one test covers both.
17. As a developer, I want one command that tests the iPad on iPadOS 26, so that I test what my iPad runs.
18. As a developer, I want a UI test to fail when the app doesn't come up, so that a broken launch isn't reported as skipped.
19. As a developer, I want `make bench` to measure every Context and then report every miss, so that one miss doesn't hide the others.
20. As a developer, I want the sample Notes in the same order at every launch, so that a failure can be repeated.
21. As an agent, I want `AGENTS.md` to name the iPad command, so that I run it when I change iPad UI.

## Implementation Decisions

### Crash in the iPad sidebar

- The prime suspect is the Command Menu field, the sidebar's header. It is the only view in a header or footer there that reads an object from the environment (`AppNavigation`). This is inferred: the crash reports don't name the view, and the crash did not reproduce on the iPadOS 26.4 simulator.
- The field is given what it needs as a parameter and reads no object from the environment, on the Mac too. A missing object is then a compile error.
- The other views handed to the iPad's `TabView` outside its tabs' content (section headers, section actions, a Filter's context menu) are checked for the same fault and fixed the same way.

### Frozen Context Swipe

- The cause is unknown. Reproduce it first, by repeating the scrolled-list UI test until it fails with the slide's steps logged, then fix the cause. A timeout that forces the slide to its end is not a fix.
- What must hold afterwards: once the finger is up, or the gesture is cancelled, the slide completes or cancels; the selected tab and `AppNavigation` agree; tabs take taps again; and the setting for animations is restored.
- The app keeps its own `UITabBarController` (ADR-0039).

### Drawing performance

- The probable cause: the properties, read after every event, build all units of the Selection, with their ids, frames and labels, only to count them. Confirm with a profile before changing it.
- The core counts without building units, and stops at three, as only "at least two" and "at least three" are asked. Which Elements form a unit is still defined in one place, shared by counting and arranging.
- If the benchmarks still miss after that, profile again. The budgets are not raised.
- The performance document gets the new measurements.

### Test fixes

- **Web:** the list lead test waits until the lead is measured. The Tag picker and Manage Tags tests wait until the dialog is gone.
- **WebDAV:** `rclone` picks a free port itself and the test reads it from its output, so no port is chosen ahead of time. If tests still fail, the port was not the cause: log what `rclone` says and look again.
- **HEIC:** the test runs on macOS and on devices, and is disabled on the iOS simulator with the reason. The conversion code is the same on both.
- **Sample Notes:** the many sample Notes get distinct times, so that their order is fixed. Today they tie and are ordered by random Item ID.
- **iPhone only:** the gesture harness suite is disabled on an iPad.
- **iPhone and iPad:**
  - Opening a tab works with the iPhone's tab bar, the iPad's top tabs and the Mac's sidebar, through one shared helper.
  - Typing `@` works with an iPad keyboard, which has two "more" keys.
  - Delete dialogs count as "at" their row or cell when they touch or overlap it, on any side.
  - The Dark Pages test checks a page that is in view on the device.
  - The Photos picker test checks that the picker shows, not that the sheet's buttons are gone.
  - The Video test scrolls and taps inside the Task's sheet.
- **Skips:** a UI test skips only for the wrong device or OS version. If the app doesn't show its first screen, it fails.

### Commands

- `make test-ipad` runs the unit and UI tests on the iPad Pro 12.9-inch (4th gen) simulator with iPadOS 26, and takes `ONLY` like the others. It names the OS, as the same iPad also exists with iOS 27.
- It stays out of `make check`, like the other simulator tests. `AGENTS.md` names it.
- `make bench` runs every benchmark and exits with an error at the end if any missed.

## Testing Decisions

- A good test checks what the user sees or what a public interface returns, waits for a condition with a time limit, and passes on every device it runs on.
- **No new seams.** Everything is tested at existing ones:

| What | Seam | Prior art |
| --- | --- | --- |
| Crash on the iPad | UI test: open a PDF Book, scroll, toggle Immersive Mode, with the sidebar shown before and not; the app keeps running | `BooksUITests` |
| Frozen Context Swipe | Gesture harness for the cause, once known; the scrolled-list UI test for the whole | `GestureHarnessTests`, `ContextTabControllerTests` |
| Align and Distribute unchanged | The Drawing `Editor`'s public interface: groups, nested groups, labels, locked Elements, a group being edited | Tests beside the align code |
| Drawing performance | The two failing benchmarks | `make bench` |
| Everything else | The tests themselves | `eventually`, `vi.waitFor` |

- The new iPad UI test guards the path but did not fail before the fix. The proof is the user's iPad.
- **Done when**, on the MacBook Air M1:
  - the scrolled-list UI test passes 60 times in a row
  - the list lead test passes 50 browser runs with all cores busy
  - the WebDAV tests pass 500 runs
  - the two iPad flakes pass 20 times in a row each
  - `make test`, `make test-ios`, `make test-ui SLOW=1`, `make test-ipad` and `make web-test-browser` each pass three times in a row
  - the Drawing benchmarks meet their budgets
- **Needs a person:** scrolling a PDF on the iPad with iPadOS 26.7, with the sidebar shown before and not, in both orientations.

## Out of Scope

- The Command Menu query over its 100 ms target (`.scratch/command-menu/issues/13`). Its benchmark keeps reporting the miss without failing.
- Flakes from earlier tickets that did not show up again: the cached cover (`.scratch/bookmarks/issues/flaky-cover-cache-identity.md`), the half-open row, the EPUB scroll position and the hex field in landscape.
- Replacing the other fixed waits in tests that never failed.
- Running Apple tests in CI.
- Retrying failed tests automatically: it would have hidden the frozen Context Swipe.

## Further Notes

- **Order:** the crash first, then the frozen Context Swipe, then performance. The test fixes don't depend on these. `make test-ipad` comes after the iPad test fixes.
- `CommandMenuUITests.testATypedTaskIsAddedWithoutSwitchingContext` failed in its only run on iPadOS 26.4, waiting for the keyboard. `make test-ipad` needs it fixed; whether the app or the test is wrong is open.
- The full UI suite has not run on iPadOS 26 yet, only Books, Command Menu and Gallery, and the unit tests not at all. Expect more findings there.
- On a new simulator the first tests can exceed the one-minute limit, as the app starts slowly.
- The CGI test did not run in the baseline (no Docker); it last passed in CI on 2026-12-19.

# Context Swipe from the screen edges, everywhere it makes sense

Status: ready-for-agent
**ADRs:** ADR-0039

## Problem Statement

On iPhone, a Context Swipe only starts on a Context's first screen, and in Tasks (Filters list), Notes and Bookmarks only on empty space, because a swipe on a row is the row's (Reject, Tags, Delete, Edit). With a full list there's hardly any empty space, so switching Context by swiping mostly fails there. On an open Filter it never works, though going back to the Filters list from the left edge does. The user knows the edge swipe as "the system's", and expects it to work for Contexts too, on top of the rows' swipe actions.

## Solution

A swipe that starts at the left or right screen edge is a Context Swipe, even when it starts on a row and even on an open Filter. A swipe that starts mid-screen behaves as today. On a pushed screen the left edge still goes back. The rows' swipe actions work as before when the swipe starts away from the edge.

| Screen | From the left edge (swipe right) | From the right edge (swipe left) |
|---|---|---|
| Filters list | resists (no Context before Tasks) | Notes |
| Filter | back to the Filters list (system) | Notes |
| Notes | Tasks, showing the last Filter or the Filters list | Drawings |
| Drawings | Notes | Bookmarks |
| Bookmarks | Drawings | Books |
| Books | Bookmarks | resists (no Context after Books) |

The rules, thresholds and feel are tuned on the device from recorded touches and checked by a usability test, and the switch gets a haptic at its threshold, a multi-Context flick and a VoiceOver gesture. The Mac's trackpad gets the same switch.

## User Stories

1. As an iPhone user, I want a swipe left from the right screen edge to switch to the next Context even when it starts on a row, so that I can switch from a full list.
2. As an iPhone user, I want a swipe right from the left screen edge to switch to the previous Context even when it starts on a row, so that I can switch back from a full list.
3. As an iPhone user, I want a swipe left from the right edge on the Filters list to switch to Notes, so that the Filters list isn't a dead end.
4. As an iPhone user, I want a swipe left from the right edge on an open Filter to switch to Notes, so that I don't have to go back to the Filters list first.
5. As an iPhone user, I want a swipe right from the left edge on an open Filter to still go back to the Filters list, so that the system's back swipe keeps its meaning.
6. As an iPhone user, I want a swipe right from anywhere on an open Filter, off its rows, to still go back as the system does, so that nothing I'm used to breaks.
7. As an iPhone user, I want a swipe right from the left edge in Notes to show Tasks as I left it (the open Filter, or the Filters list if none), so that I come back where I was.
8. As an iPhone user, I want a swipe right from the left edge in Bookmarks to switch to Drawings, even on a row, so that the order of Contexts works both ways.
9. As an iPhone user, I want a swipe left from the right edge in Bookmarks to switch to Books, even on a row, so that I reach Books from a full list.
10. As an iPhone user, I want a swipe right from the left edge on the Filters list to resist and spring back, so that I can tell there's no Context before Tasks.
11. As an iPhone user, I want a swipe left from the right edge in Books to resist and spring back, so that I can tell there's no Context after Books.
12. As an iPhone user, I want a swipe that starts mid-row, away from the edges, to reveal the row's swipe actions as today, so that I can still Reject, Tag, Edit or Delete.
13. As an iPhone user, I want a full swipe started mid-row to still run the row's action, so that I keep the quick Delete or Reject.
14. As an iPhone user, I want a swipe on empty space to switch Context as today, so that I keep the habit I have.
15. As an iPhone user, I want a swipe anywhere in Drawings and Books to switch Context as today, so that the galleries stay easy.
16. As an iPhone user, I want the edge zone to be narrow and the same as the system's back swipe, so that it doesn't take over row swipes I start near the edge.
17. As an iPhone user, I want an edge swipe that turns vertical to scroll instead, so that scrolling near the edge isn't stolen.
18. As an iPhone user, I want an edge swipe to slide the neighbouring Context in with my finger, live, spring on release and be catchable, exactly as the Context Swipe does today, so that both swipes feel the same.
19. As an iPhone user, I want an edge swipe in the wrong direction (e.g. leftward from the left edge) to do nothing, so that a stray touch has no effect.
20. As an iPhone user, I want no Context Swipe from any edge while a Drawing or a Book is open, or a sheet is up, so that the Canvas, the Reader and sheets keep every gesture.
21. As an iPhone user, I want no Context Swipe from the right edge on an open Note or Article, so that text selection and reading near the edge aren't hijacked.
22. As an iPhone user, I want a light haptic tick when a swipe passes the point where it would complete, and another if I pull it back, so that I feel whether letting go will switch.
23. As an iPhone user, I want a strong flick to go two Contexts on, so that I can reach a far Context quickly.
24. As an iPhone user, I want a multi-Context flick never to pass Tasks or Books, so that it ends at the ends.
25. As an iPhone user, I want the selection, tab item, "+" and the switch haptic to change only when the switch completes, as today, so that the tab bar tells the truth.
26. As an iPhone user with Reduce Motion on, I want edge swipes to cross-fade as the Context Swipe does, so that my setting is respected.
27. As a VoiceOver user, I want a three-finger swipe left or right on a Context's first screen to switch to the neighbouring Context, so that I have the swipe without a precise edge gesture.
28. As a VoiceOver user, I want the switch announced and focus moved to the new Context, as today, so that I know where I am.
29. As a Mac user, I want a two-finger trackpad swipe left or right on a Context's first screen to switch Context, so that the Mac matches the iPhone.
30. As a Mac user, I want a trackpad swipe on an open Filter to keep doing what the system does there, so that navigation stays predictable.
31. As a Mac user, I want the trackpad swipe to honour the system's "Swipe between pages" setting, so that the app respects my preferences.
32. As an iPhone user, I want the edge zone, distances and flick speed tuned from real use, so that the swipe neither fires by accident nor fails when I mean it.
33. As an iPhone user, I want swiping to run at the display's full refresh rate with no dropped frames, so that it looks smooth.
34. As an iPhone user, I want edge swipes to keep working after an iOS update, so that a system change doesn't silently break them.
35. As a developer, I want the full rule table as plain logic, tested without UI, so that changes to the rules are safe.
36. As a developer, I want a harness that sends real touch sequences into the app and reports which gesture won, so that row, edge, back and scroll conflicts are checked for every screen without flaky UI tests.
37. As a developer, I want recorded touch traces replayed against the swipe's decisions, so that tuning thresholds is checked against real swipes.
38. As a developer, I want the existing Context Swipe tests to pass unchanged, so that today's behaviour is kept.

## Implementation Decisions

- **Two edge recognizers.** The iPhone tab controller gets a left and a right `UIScreenEdgePanGestureRecognizer` beside today's pan, driving the same slide (`ContextSlide`, `ContextTabController.beginSwipe`). The edge, not the first velocity, sets the step: right edge 1, left edge −1. Today's pan keeps its rules.
- **One rule, pure, in `ContextSwipe`.** Every recognizer asks one function whether to start, given where the touch began, the Context, whether a screen is pushed, and whether the touch is on a row. Its shape:

  ```swift
  enum Start { case middle, leadingEdge, trailingEdge }
  static func starts(from: Start, in: AppContext, isPushed: Bool, isOnRow: Bool) -> Bool
  ```

  - `middle`: today's rule (first screen, rows only in Drawings and Books).
  - `leadingEdge`: first screens only, rows included; on a pushed screen it never starts, so the navigation stack's back swipe (and iOS 26's swipe back from anywhere) wins.
  - `trailingEdge`: first screens, rows included, and pushed screens of a Context whose pushed screen is a list, which is only the Tasks Filter (a property on `AppContext`). Not an open Note or Article.
  - `canSwitchContext` still blocks all of it while an Item is open.
- **The edge beats the row.** An edge recognizer is required to fail before any other pan begins: the List's swipe actions, SwiftUI's swipe-actions container on the Filter (iOS 27), and scroll views. An edge recognizer fails as soon as a touch isn't at the edge, so mid-screen row swipes aren't delayed. If SwiftUI's private recognizer doesn't wait, it's matched by its view, not by type. That is checked first, in the harness, before the build-out.
- **"Last Filter" needs nothing new.** The Tasks tab keeps its stack (`TasksModel.openFilterPath`), so it slides in with the open Filter or the Filters list.
- **Threshold haptic.** `ContextSwipe` gains a pure "would complete" query on the current translation and velocity; crossing it either way plays a light impact. The switch's selection haptic on completion stays.
- **Multi-Context flick.** `ContextSwipe` decides how many Contexts a release goes on (1 or 2, clamped to the ends) from the release velocity. A two-step switch completes the slide to the neighbour and then the next one at once, without a second interactive transition (the spike in `context-swipe-transition` found naive back-to-back transitions blank the screen).
- **VoiceOver.** Each Context's first screen handles `accessibilityScroll` left and right by switching Context, through the same `beginSwipe`/`swipeEnded` path, non-interactively.
- **Mac.** The Context's first screen reacts to the trackpad's swipe-between-pages event with the same `ContextSwipe` direction rules, only when the system setting allows it, switching with the existing selection change (no slide). A Filter keeps the system's behaviour.
- **Tuning.** Edge width, distance, flick speed and the two-Context speed come from touch traces recorded on the iPhone 15 Pro in a debug-only recorder that is not in release builds. The constants stay in `ContextSwipe`.
- **Usability check.** Before the edge swipe ships, five or more people try it on Notes, Bookmarks and a Filter. The question is whether full swipes from the right edge (Delete, Reject) now switch Context by mistake. If they do, the trailing edge rule is narrowed (e.g. a smaller zone, or rows keep the trailing edge) and the table above changes.
- **Glossary.** **Context Swipe** becomes: "The horizontal swipe that switches to a Context's neighbour in tab order (iPhone): on a first screen, or from a screen edge, also over rows and on a Filter." No ADR: it extends ADR-0039's swipe without a new trade-off.

## Testing Decisions

- Good tests check behaviour: which Context or screen is in front after a gesture, which row action shows. Not recognizer internals or view hierarchy shapes.
- **Unit seam: `ContextSwipe`** (prior art: `ContextSwipeTests`). Test first:
  - the whole table above as cases of `starts(from:in:isPushed:isOnRow:)`, including the left edge on a Filter (no) and the right edge on an open Note (no);
  - the threshold query, crossing both ways;
  - the number of Contexts a release goes on, clamped at Tasks and Books;
  - replayed touch traces, as fixtures, ending in the expected decision.
- **Unit seam: `ContextTabController`** (prior art: `ContextTabControllerTests`): a two-step switch ends on the Context two on and sets `AppNavigation.selected` once; the VoiceOver scroll switches.
- **Gesture harness: a new seam at the app's window.** It sends synthesized touch sequences (start, path, timing) to the iPhone window in a hosted test and reports which Context, screen and row action resulted. It's the one new seam; it covers the arbitration that unit tests can't and that XCUITest synthesizes unreliably at the edges. It runs every screen × edge × on-row/off-row case.
- **UI seam: `ContextSwipeUITests`** (prior art: its tests, which pass unchanged). Add one smoke test per kind, starting a few points from the edge in absolute points:
  - Notes, right edge on a row → Drawings; left edge on a row → Tasks;
  - Filter, right edge → Notes; left edge → Filters list;
  - mid-row swipe still shows Delete (existing test).
- **Mac:** a unit test of the direction rule for the trackpad event; by hand with the system setting on and off.
- **By hand / instruments:** the haptics on the device; Instruments animation hitches on the iPhone 15 Pro, release build, no dropped frames during an edge drag; VoiceOver three-finger swipe.
- **Every iOS beta:** the harness runs against it; a change in SwiftUI's swipe actions shows there first. File Feedback with Apple for a public way to order `swipeActions` against other gestures.

## Out of Scope

- Own swipe actions or an own navigation container to control arbitration: gives up native behaviour for code to maintain.
- One horizontal pager across Filters list, Filter and the Contexts: the flow isn't a strip (the Filters list's left swipe skips the Filter), and the tab bar plus navigation stack already model it.
- iPad: it keeps `TabView` and the sidebar (ADR-0039 chooses the host by device); a Context Swipe there needs its own ADR.
- The web app: it has no Context Swipe yet; that's its own spec.
- Edge swipes on pushed screens other than the Filter.
- Changing the order of Contexts or the tab bar's look.

## Further Notes

- Today's rules live in `ContextSwipeGesture` (`shouldReceive`: first screen only; `gestureRecognizerShouldBegin`: rows only in Drawings and Books).
- Apple's own tab apps don't swipe between tabs, because of exactly the row and back-swipe conflicts; the edge rule keeps the conflict to a narrow zone, and the usability check decides whether the trailing edge is worth it.
- Build order: harness and arbitration spike, rule table and edge recognizers, usability check, then haptic, flick, VoiceOver, Mac, tuning.

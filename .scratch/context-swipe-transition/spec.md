# Context swipe transition: the next Context slides in with the finger

Status: ready-for-agent
**ADRs:** none

## Problem Statement

On iPhone, swiping left or right on a Context's first screen switches to the neighbouring Context, but it doesn't look native. Only the current Context moves with the finger. It leaves an empty black (dark) or white (light) area behind, because the next Context isn't drawn until the swipe is over. On release, the current Context finishes sliding out over that empty area, and only then does the next one slide in from the other side. The user can't see where the swipe leads until it has ended. The two separate slides look like the screen flickers instead of turning a page.

## Solution

On iPhone, the tab bar becomes a native UIKit tab bar controller that the app owns. Swiping between Contexts uses UIKit's interactive tab transition. While the finger moves, the current Context and its neighbour sit side by side, both live and as they were left: same scroll position, navigation bar and large title. When the finger lifts, the swipe either completes or springs back, keeping the finger's speed. The user can change their mind mid-swipe and the movement follows. There is never an empty area. Tapping a tab bar item switches exactly as before. The tab bar, its minimising on scroll, the "+" accessory and the Command Menu field look and behave as they do today.

iPad and Mac keep the SwiftUI tab view and sidebar unchanged.

## User Stories

1. As an iPhone user, I want to see the neighbouring Context next to the current one while I swipe, so that I know where the swipe leads before I let go.
2. As an iPhone user, I want the neighbouring Context to show exactly as I left it (scroll position, title, toolbar), so that there's no jump when the swipe completes.
3. As an iPhone user, I want the neighbouring Context to show its real content even if I haven't opened it since launch, so that the preview is never blank or stale.
4. As an iPhone user, I want both Contexts to move with my finger, one pixel each per pixel of drag, so that the swipe feels physically attached.
5. As an iPhone user, I want never to see an empty black or white area during a swipe, so that it looks like a native page turn.
6. As an iPhone user, I want a short slow drag, released, to spring back to the current Context, so that an accidental drag does nothing.
7. As an iPhone user, I want a quick flick to complete the switch even if it's short, so that switching takes little effort.
8. As an iPhone user, I want a long drag to complete the switch on release, so that a deliberate slow swipe works too.
9. As an iPhone user, I want a flick back against the drag to cancel the switch, so that I can change my mind at the last moment.
10. As an iPhone user, I want to reverse direction mid-swipe and have the Contexts follow, so that the swipe is never locked in before I let go.
11. As an iPhone user, I want the finishing or cancelling animation to start at my finger's speed and settle with a spring, so that the release feels continuous with the drag.
12. As an iPhone user, I want to catch a Context that is still settling with a new swipe, so that fast successive swipes aren't blocked.
13. As an iPhone user, I want to swipe across several Contexts in a row (Tasks → Notes → Drawings), so that I can go further than one neighbour quickly.
14. As an iPhone user, I want a swipe past the first (Tasks) or last (Books) Context to resist and spring back, so that I can tell there is nothing further.
15. As an iPhone user, I want a light selection haptic when a swipe switches Context, so that I feel the switch as I do today.
16. As an iPhone user, I want the tab bar's selected item to change when the switch completes and not when it's cancelled, so that the tab bar always tells the truth.
17. As an iPhone user, I want the tab bar itself to stay still during a swipe, so that only content moves, as in native paging.
18. As an iPhone user, I want tapping a tab bar item to switch Context as it does today, so that the swipe is an addition and not a change of habit.
19. As an iPhone user, I want tapping the selected tab again to pop to its first screen and scroll to the top, as in every native app, so that I keep that reflex.
20. As an iPhone user, I want the tab bar to minimise on scroll down as it does today, so that content keeps its room.
21. As an iPhone user, I want the "+" above the tab bar (or beside it while minimised) to belong to the Context in front, and to change only when the switch completes, so that "+" always adds to the Context I see.
22. As an iPhone user, I want the floating Command Menu field and its pull-down to work in every Context as today, so that nothing is lost.
23. As an iPhone user, I want a horizontal swipe on a Task, Note or Bookmark row to still reveal its swipe actions and not switch Context, so that I can still Delete, Reject or Tag.
24. As an iPhone user, I want a horizontal swipe on a Drawing or a Book to switch Context, so that the gallery Contexts can be swiped anywhere, as today.
25. As an iPhone user, I want the edge swipe back from a pushed screen (a Filter, a Note, a Bookmark) to go back and not switch Context, so that navigation stays predictable.
26. As an iPhone user, I want swiping to switch Context only from a Context's first screen, so that pushed screens keep their own gestures.
27. As an iPhone user, I want vertical scrolling not to start a Context swipe, and a Context swipe not to scroll the list, so that the two never fight.
28. As an iPhone user, I want no Context swipe while a Drawing or a Book is open full screen, or a sheet is up, so that the Canvas and the Reader keep every gesture.
29. As an iPhone user, I want each Context to keep its pushed screens, its scroll position and its edits while I visit another, so that switching back loses nothing.
30. As an iPhone user, I want the app to open on the Context I used last, as today, so that launching continues where I left off.
31. As an iPhone user, I want links (`penta://<context>/<id>`) and the Command Menu to switch Context and open the Item as today, so that every way in still works.
32. As an iPhone user, I want Settings to open as a sheet over the tabs as today, so that nothing moves.
33. As an iPhone user, I want the Theme, Appearance and accent colours to apply to every Context, including the one sliding in, so that the preview doesn't flash another look.
34. As an iPhone user, I want the tab labels to show in the Theme's text colour when unselected, as today, so that a Theme still covers the tab bar.
35. As an iPhone user in landscape, I want the swipe to work and to slide by the full width, so that rotation doesn't break it.
36. As an iPhone user with Reduce Motion on, I want a swipe to switch Contexts with a cross-fade and no sliding, so that the app respects my setting.
37. As a VoiceOver user, I want the Context switch to be announced and the focus to move to the new Context, so that I know where I am.
38. As a VoiceOver user, I want the tab bar items to stay the way to switch Contexts, so that I don't need a swipe gesture.
39. As an iPhone user, I want the swipe to run at the display's full refresh rate (120 Hz on the iPhone 15 Pro), so that it looks smooth.
40. As an iPhone user, I want switching Context not to use more memory than today, so that the app stays light.
41. As an iPad or Mac user, I want my tab bar, sidebar and Filters sidebar to stay exactly as they are, so that this iPhone change doesn't touch me.
42. As a developer, I want the swipe's decision (start, follow, complete or cancel) to be plain logic tested without UI, so that changes to the feel are safe.
43. As a developer, I want the existing Context swipe UI tests to keep passing unchanged, so that the new host keeps the behaviour.

## Implementation Decisions

- **iPhone host:** on iPhone (phone idiom) the Contexts are hosted in a `UITabBarController` owned by the app and bridged into SwiftUI as a view controller representable. It's the "tabs" part of the main content view on iPhone only. iPad keeps the SwiftUI `TabView` with `sidebarAdaptable` and the Filters section. Mac keeps its split view. The switch depends on the device, not the size class, so that iPhone layouts never mix the two hosts.
- **One child per Context:** each of the five Contexts is a `UIHostingController` that holds the same SwiftUI it holds today: the Context's `NavigationStack`, bound to its path, with its first screen, first-screen title and theming. The children are built once and kept, so each Context keeps its state as the `TabView` does today. They're created lazily on first show or first preview, never rebuilt.
- **Environment:** every hosting controller gets the same environment the `TabView` content gets today: the app's models (navigation, library, cloud, tasks, notes, bookmarks, themes, gallery), palette, colour scheme, themed modifiers and the command-menu layer environment. One "context root" view builder is shared by both hosts so the environment can't drift.
- **Selection sync:** the controller's selected index and `AppNavigation.selected` are kept in sync in both directions. A tap on a tab item sets the navigation. A navigation change from links, the Command Menu or the last-Context restore selects the tab without animation. An interactive swipe sets the navigation only when the transition completes, never on cancel.
- **Interactive transition:** the controller's delegate (the app's own, as the controller is the app's) provides:
  - an animation controller that lays the destination Context's view beside the current one in the transition container and moves both by the container width, with the tab bar outside the container and still;
  - an interaction controller driven by the Context swipe pan: progress = |translation| / container width. With no neighbour, no transition starts and the content follows with the existing one-third resistance, springing back on release.
  - completion through a `UIViewPropertyAnimator` with a spring whose initial velocity is the pan's release velocity relative to the remaining distance. The animation is interruptible (story 12).
- **Decision logic stays in `ContextSwipe`:** the existing pure functions keep deciding whether a pan starts (mostly horizontal), which neighbour it leads to, and whether a release completes (far enough or a flick, not flicked back). Two are added:
  - `progress(translation:width:)` gives the transition's fraction, clamped 0…1;
  - `completes(translation:velocity:)` (or reusing `step`) gives complete or cancel for a given direction.

  The `ContextPager` offset model and the two-phase out/in `turn` go away. The resistance offset stays for the ends.
- **Gesture rules unchanged:** the pan keeps today's rules. It starts only on a Context's first screen with no Item open (`canSwitchContext`), mostly horizontal. It ignores row swipe actions except in Drawings and Books, holds scroll views back, and leaves the navigation stack's edge-back gesture to win on pushed screens. Without a SwiftUI `.gesture` attachment point, the pan is installed on the tab bar controller's view in UIKit. Each touch asks the Context in front whether it's on its first screen and whether it allows the swipe on rows.
- **Tab bar features moved to UIKit equivalents:**
  - tab items with the Context's title, symbol and accessibility identifiers as today (UI tests rely on them);
  - unselected tab label colour from the Theme via tab bar appearance;
  - minimise on scroll down via the controller's `tabBarMinimizeBehavior`;
  - the "+" as the controller's `bottomAccessory`, a hosting view showing the "+" of the Context in front;
  - tapping the selected tab pops to its root and scrolls to the top (UIKit default).
- **"+" across the hosting boundary:** SwiftUI preferences don't flow out of a `UIHostingController`. So each Context's root reports its "+" (title, identifier, action, or none) to a small observable owned by the host, keyed by Context. The accessory shows the entry of the selected Context, and the selection only changes on completion (story 21). The accessory's expanded/inline placement still sets the `addButtonIsExpanded` environment for screens that place things beside it. iPad keeps its preference-based path. If unifying is cheap, both hosts use the observable.
- **Reduce Motion:** with Reduce Motion on, the animation controller cross-fades instead of sliding. The interactive drag still tracks the finger with an opacity change.
- **Accessibility:** on completion, post a screen-changed notification to the new Context's first screen. Tab items stay the accessible way to switch.
- **ADR:** record an app-wide ADR that the iPhone tabs are an owned `UITabBarController` for an interactive Context transition, and why: SwiftUI's `TabView` draws only the selected tab, and a SwiftUI-only preview or snapshot can't be seamless. Name the cost: the tab features are reimplemented for iPhone. Add **Context Swipe** to the App glossary: the horizontal swipe on a Context's first screen that switches to its neighbour in tab order.
- **Before the build-out:** first spike the interactive delegate transition on the iOS 26/27 Liquid Glass tab bar (custom animation and interaction controllers still honoured, accessory and minimise still working). If the system ignores the custom transition, stop and report rather than fall back to hijacking SwiftUI's controller.

## Testing Decisions

- Good tests exercise external behaviour: which Context is in front after a gesture, what the "+" says, that state is kept. They don't test animator internals, view hierarchy shapes or private UIKit views.
- **Unit seam: `ContextSwipe`** (prior art: the `ContextSwipeTests` suite). Extend it test-first for:
  - progress from translation and width (proportional, clamped, zero width safe);
  - complete or cancel on release for far drags, short flicks, flicks back and reversals mid-swipe;
  - resistance at the ends.
- **Unit seam: selection sync and "+" source** (prior art: `AppNavigationTests`, `NavigationTests`):
  - a completed transition sets `AppNavigation.selected`; a cancelled one doesn't;
  - an external navigation change selects the tab;
  - the "+" shown is the selected Context's.
- **UI seam: `ContextSwipeUITests`** (prior art: the existing tests in the Context tabs UI tests; they must keep passing unchanged). Add:
  - a short slow drag stays on the current Context;
  - two swipes in a row go two Contexts on;
  - after swiping away and back, a scrolled list is still scrolled (the row seen before is still hittable);
  - tapping tab items still switches;
  - the "+" identifier matches the Context in front after a swipe.
- **UI seam: `ContextTabsUITests`** and the Tasks, Notes, Bookmarks, Books and Command Menu UI tests. They all run through the iPhone host and must pass as they are. They cover the accessory, Settings sheet, links and pushed screens.
- What happens mid-swipe (both Contexts visible, no empty area) can't be checked reliably by XCUITest while the finger is down. Check it by eye on a device or simulator recording, and with `make screenshot DEVICE=iphone` for the resting layout (no regression in tab bar, accessory, title).
- Performance: a drag must not drop frames on the iPhone 15 Pro. Check with Instruments' animation hitches on the release build. Memory with all five Contexts visited must not exceed today's `TabView` figure.

## Out of Scope

- iPad, Mac and the web app: no Context swipe there, and their tab bar and sidebar stay unchanged.
- Swiping between Filters inside Tasks, or between Items inside a Context.
- Changing which screens allow the swipe, or the thresholds for distance, flick speed and direction.
- Changing the order of the Contexts or the tab bar's look.
- A SwiftUI-only preview copy, snapshots, or a custom paging `ScrollView`. These were considered and rejected as not seamless or not native.

## Further Notes

- Today's behaviour lives in the Context swipe file (`ContextSwipe`, `ContextPager`, `SwipeSwitchesContext`, `SwipeRecognizer`) and the iPhone part of the main content view's `tabs`. The two-phase out/in slide is what the screen recording shows: Bookmarks slides out over black, then Books slides in.
- Apple's own tab-bar apps don't switch tabs by swiping, because the gesture competes with row actions and the edge back-swipe. The row and edge rules above exist to keep that conflict contained.
- Introduced by the commits "swipe left or right to switch Contexts on iPhone" and "the Context follows the finger while swiping between Contexts".

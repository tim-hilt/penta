# 03: iPhone Contexts in an app-owned UITabBarController

Spec: .scratch/context-swipe-transition/spec.md
**ADRs:** none

**What to build:** On iPhone (phone idiom) the five Contexts are hosted in a `UITabBarController` that the app owns, bridged into the main content view. There's one `UIHostingController` per Context, built from the shared Context root (02), created lazily and kept. For the user it looks and works as today:
- tab items with the Context's title, symbol and identifiers, unselected labels in the Theme's text colour;
- tap to switch, and a tap on the selected tab pops to its first screen;
- the tab bar minimises on scroll down;
- the "+" is the controller's `bottomAccessory`, showing the selected Context's "+";
- Settings sheet, Command Menu field and pull-down, links and the last-Context restore all work.

The selection is kept in sync with `AppNavigation.selected` both ways. Today's SwiftUI Context swipe keeps working inside the hosted Contexts; the empty area during the swipe stays for now and goes in 04. iPad and Mac are untouched. Also records the ADR "iPhone tabs are an app-owned UITabBarController" (the why: `TabView` draws only the selected tab; the cost: tab features rebuilt for iPhone) and adds **Context Swipe** to the App glossary.

**Blocked by:** 01 (answer: custom transition honoured), 02

**Status:** done

- [x] Unit tests (test first): a tab tap sets `AppNavigation.selected`; an outside change (link, Command Menu, restore) selects the tab without animation
- [x] Each Context keeps its pushed screens and scroll position across switches (UI test: scroll Notes, switch away and back by tab, the row seen before is still hittable)
- [x] The "+" identifier matches the Context in front after a tab tap (UI test)
- [ ] Full `make test-ui` passes on iPhone, including `ContextTabsUITests` and `ContextSwipeUITests` unchanged; iPad UI tests pass unchanged
  - Open: iPhone passes except `NoteAutoscrollUITests.testHoldingTheEndHandleAtTheKeyboardScrollsDown`; iPad has 31 failures. Both fail on the base commit too (`.scratch/failing-ui-note-autoscroll-end-handle.md`, `.scratch/ipad-ui-tests.md`).
- [x] `make screenshot DEVICE=iphone` (`SCREEN=tasks` too) matches today's tab bar, accessory and large title, in light and Dark mode and under a Theme
- [x] Memory with all five Contexts visited is no higher than with the `TabView`
  - iPhone 15 Pro simulator, `-UITestingOpenNotes`, each tab visited twice: footprint 42–50 MB, against 51 MB with the `TabView` (a2c9db5).
- [x] ADR and glossary entry written, lean
- [x] `make check` passes

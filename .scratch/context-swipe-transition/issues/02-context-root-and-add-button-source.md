# 02: Prefactor: shared Context root builder and a "+" that crosses hosting boundaries

Spec: .scratch/context-swipe-transition/spec.md
**ADRs:** none

**What to build:** Make the host swap easy, with no visible change. First, one builder makes a Context's whole tab content (its `NavigationStack` on its path, first screen, first-screen title, the Context swipe, theming) and the environment it needs, for any host to use. Second, each Context's first screen reports its "+" (title, identifier, action, or none while covered) to a small observable keyed by Context, instead of a SwiftUI preference that can't leave a `UIHostingController`. The existing `TabView` accessory and the iPad floating "+" read it for the selected Context. The accessory's expanded or inline placement still sets `addButtonIsExpanded`.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Unit tests (test first): the "+" shown is the selected Context's; changing selection changes it; a covered screen reports none; a pushed screen's "+" wins over its first screen's as today
- [ ] The "+" preference path is removed; the iPhone accessory and the iPad floating "+" behave as before
- [ ] `ContextTabsUITests`, `ContextSwipeUITests` and the Tasks, Notes, Bookmarks and Books UI tests pass unchanged
- [ ] `make screenshot DEVICE=iphone` and `DEVICE=ipad` look as before
- [ ] `make check` passes

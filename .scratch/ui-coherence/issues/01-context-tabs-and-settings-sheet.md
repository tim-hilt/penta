# 01: Context tabs and the Settings sheet

Spec: .scratch/ui-coherence/spec.md
**ADRs:** none

**What to build:** The sidebar page goes away. On iPhone the five Contexts are tabs in a tab bar that minimises on scroll down; on iPad the same tabs can turn into a sidebar; the Mac keeps its sidebar. Each tab keeps its own pushed screens (a Filter, a Note, an Article) across switches, and tapping the selected tab again returns to its first screen. Settings opens as a sheet from a gear, the last toolbar item of every Context's first screen on iPhone and iPad; Tags, Cloud Backing and Books push inside the sheet, which has a close button. The Mac keeps ⌘, and ⌘1–⌘5. Open Drawings and Books still fill the window; `penta://` Links select their tab; the last Context is still remembered per Device. Spec stories 1–22.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] A `TabView` (`.sidebarAdaptable`) replaces the split view, the compact-column binding and the pinned Settings strip; the tabs are in `AppContext` order with their symbols
- [x] Each tab owns a `NavigationStack` bound to its Context's existing path in its model; switching tabs and back keeps the pushed screen (UI test)
- [x] No Context's first screen shows a Back chevron on iPhone
- [x] `AppNavigation` drops `Destination`; `isShowingSettings` presents the Settings sheet; `follow(_:)`, the remembered Context and the `-UITesting…` launch selection keep working (`AppNavigationTests` updated)
- [x] The Settings gear is last in the trailing toolbar of every Context's first screen on iPhone and iPad, not on pushed screens, not on the Mac; it keeps the `settings` identifier
- [x] The Settings sheet has its own stack and a close button; closing returns to the exact screen it was opened from (UI test)
- [x] The Drawings "Cloud Backing needs attention" button opens the Settings sheet
- [x] `-UITestingOpenSettings` and `make screenshot SCREEN=settings` show the sheet
- [x] Every UI test that navigated through the sidebar or the Settings row is updated; `make check` passes
- [x] Screenshots on mac, ipad and iphone reviewed by eye

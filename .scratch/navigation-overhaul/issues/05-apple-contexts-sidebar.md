# 05: Apple Contexts sidebar

Spec: .scratch/navigation-overhaul/spec.md
**ADRs:** none

**What to build:** `NavigationSplitView` replaces the Contexts `TabView` on every Apple platform. On iPhone the app opens straight into the last Context; the sidebar button at the top left or the left-edge swipe shows the Context list, and picking one shows it. On iPad the sidebar is a column the user shows and hides. The Settings gear goes from every Context's toolbar; on iPhone and iPad a Settings row pinned to the bottom of the sidebar opens today's Settings as a destination instead of a sheet. The Mac keeps its sidebar and ⌘, Settings window, with no Settings row.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Contexts in the fixed order with their symbols; last Context remembered per Device
- [x] An open Drawing or Book still fills the window; going back returns to its Context
- [x] `penta://` links and ⌘1–⌘5 still work
- [x] `SettingsButton` removed from Tasks, Drawings, Books and Coming soon; the Settings sheet removed on iOS
- [x] `AppNavigationTests` cover selection, the Settings destination and links; UI tests reaching Contexts via tabs updated
- [x] `make screenshot` checked on iphone, ipad and mac
- [x] `.scratch/contexts/spec.md` stories 2, 3 and 19 marked superseded by this spec

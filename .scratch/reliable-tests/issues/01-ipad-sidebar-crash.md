# 01: Scrolling a PDF on the iPad no longer crashes the app

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** A reader on an iPad scrolls a PDF Book, and Immersive Mode comes and goes, without a crash. The two crash reports show a missing environment object while UIKit lays out a header or footer of the tab sidebar. The suspect is the Command Menu field in the sidebar's header, the only such view that reads an object from the environment. This is inferred: the reports don't name the view, and the crash did not reproduce on the iPadOS 26.4 simulator.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The Command Menu field gets what it needs as a parameter, on iPad and Mac, and reads no object from the environment.
- [ ] The other views handed to the iPad's `TabView` outside its tabs' content (section headers, section actions, a Filter's context menu) are checked, and fixed the same way where they read one.
- [ ] The field still opens the Command Menu from the sidebar (`testTheSidebarFieldOpensTheMenu` on the iPad).
- [ ] New iPad UI test: open a PDF Book, scroll, toggle Immersive Mode, with the sidebar shown before and not; the app keeps running. It passes on iPadOS 26. Each case stays under the one-minute limit.
- [ ] `make check` and `make test` pass.

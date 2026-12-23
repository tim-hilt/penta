# 11: Confirm on the iPad that the PDF crash is gone

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** The crash did not reproduce on a simulator, so only the user's iPad (iPadOS 26.7) can show that ticket 01 fixed it. Install the build with ticket 01 and read a PDF Book.

**Blocked by:** 01

**Status:** ready-for-human

- [ ] Scroll a PDF up and down and toggle Immersive Mode, in portrait and landscape, with the sidebar shown before opening the Book and not: no crash.
- [ ] If it still crashes, add the crash report to ticket 01 and reopen it.

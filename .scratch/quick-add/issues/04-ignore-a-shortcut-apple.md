# 04: Ignore a Shortcut (Apple)

Spec: .scratch/quick-add/spec.md
**ADRs:** none

**What to build:** Tapping or clicking a highlighted Shortcut Ignores it: the highlight goes and the text stays in the Title as plain text. The Ignore holds while typing elsewhere, and is cleared by editing inside that text, so deleting and retyping makes it a Shortcut again. VoiceOver reads each Shortcut with its meaning ("p1, Priority 1", "@bug, Tag bug") and offers an "Ignore" action.

**Blocked by:** 02

**Status:** done

- [x] Quick Add can Ignore the Shortcut at a position; Ignores shift with edits before them and clear when an edit touches them (tested)
- [x] An Ignored Shortcut is part of the Title and doesn't set Priority or Tags (tested)
- [x] A tap inside a highlight in the Apple field Ignores it on Mac, iPad and iPhone
- [x] Each Shortcut has an accessibility label with its meaning and an "Ignore" custom action
- [x] `make check` passes

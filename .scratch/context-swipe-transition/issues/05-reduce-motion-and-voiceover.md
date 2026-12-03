# 05: Context Swipe under Reduce Motion and VoiceOver

Spec: .scratch/context-swipe-transition/spec.md
**ADRs:** ADR from 03 (iPhone tabs are an app-owned UITabBarController)

**What to build:** With Reduce Motion on, a Context Swipe switches with a cross-fade that follows the finger, not a slide, and so does the transition on completion. When a switch completes, VoiceOver announces the new Context and its focus moves to that Context's first screen. Tab items stay the accessible way to switch.

**Blocked by:** 04

**Status:** in-review

- [x] Unit test: the transition chosen for Reduce Motion on/off (slide vs cross-fade), through the seam that reads the setting
- [ ] Checked by eye with Reduce Motion on: no sliding, the cross-fade tracks the drag, cancel restores fully
  - Open: not done.
- [ ] Checked with VoiceOver: the switch is announced and focus lands in the new Context
  - Open: not done.
- [x] `make check` passes

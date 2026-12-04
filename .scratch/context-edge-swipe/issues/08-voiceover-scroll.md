# 08: VoiceOver's three-finger swipe switches Context

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** ADR-0039

**What to build:** On iPhone with VoiceOver, a three-finger swipe left or right on a Context's first screen (and on an open Filter, to the left) switches to the neighbouring Context, following the same start rule. It switches without the interactive slide, announces the new Context and moves focus to its first screen as a completed Context Swipe does. Nothing past the ends.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Unit test: an accessibility scroll left/right selects the neighbour, none past the ends
- [ ] Checked by hand with VoiceOver: announced, focus lands in the new Context
- [ ] `make check` passes

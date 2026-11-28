# 02: Dimensions fade out, VoiceOver announces them

Spec: .scratch/dimensions/spec.md
**ADRs:** ADR-0008

**Blocked by:** 01

**Status:** done

**What to build:** When a resize ends, Dimensions fade out over about 0.4 s instead of vanishing, so that quick successive resizes don't flicker. A resize that starts during the fade brings them back at full strength at once. Nothing animates when they appear. While Dimensions are on, VoiceOver announces the last values when the gesture ends ("width 11.40, height 10.90", or "length 11.40" once ticket 04 lands). The fade is the client's: the core has no timers.

- [x] Apple: when the Dimensions output goes away, the renderer keeps the last Dimensions and fades them out over about 0.4 s
- [x] Apple: a new Dimensions output during the fade replaces the fading one at full opacity
- [x] Apple: no fade-in on appearance
- [x] Apple: with VoiceOver running, the final labels are announced once when Dimensions go away at the end of a gesture
- [x] No fade or announcement while the setting is off

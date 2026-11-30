# 02: Preview cards in Settings (web)

Spec: ../spec.md
**ADRs:** ADR-0038

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** The Theme fieldset shows a grid of Preview cards: background, name in the text colour, in the variant now in effect. Tapping one applies the Theme live; the selected card is marked; cards flip when Appearance changes.

- [ ] One card per Theme, Excalidraw first
- [ ] Cards flip with Appearance without reload
- [ ] Selecting applies at once and marks the card
- [ ] Keyboard and screen reader operable (radio semantics)
- [ ] Component test covers select and flip

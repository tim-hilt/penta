# 02: Preview cards in Settings (web)

Spec: ../spec.md
**ADRs:** ADR-0038

**Status:** in-review

**Blocked by:** 01

**What to build:** The Theme fieldset shows a grid of Preview cards: background, name in the text colour, in the variant now in effect. Tapping one applies the Theme live; the selected card is marked; cards flip when Appearance changes.

- [x] One card per Theme, Excalidraw first
- [x] Cards flip with Appearance without reload
- [x] Selecting applies at once and marks the card
- [x] Keyboard and screen reader operable (radio semantics)
- [x] Component test covers select and flip

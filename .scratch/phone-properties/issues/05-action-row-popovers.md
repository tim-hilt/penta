# 05: Action row triggers and popovers replace the phone sheet

Spec: .scratch/phone-properties/spec.md
**ADRs:** ADR-0013, ADR-0006, ADR-0010

**Blocked by:** 03 (reusable panel groups and colour picker), 04 (custom popover)

**Status:** done

**What to build:** On the phone, the Action row shows one trigger per concern, decided by what the core says applies to the armed Tool or Selection: Stroke swatch, Background swatch, Properties (sliders), `Tт` and Actions (`…`, with a Selection only). Each opens its custom popover: Stroke and Background show a title and the full colour picker straight away (no top picks); Properties shows fill, stroke width, stroke style, sloppiness, edges and opacity as they apply; `Tт` shows font size and text align; `…` shows Layers, Duplicate and Delete. Popovers stay open while their options are tapped, a tap on another trigger switches in one tap, a tap on the open trigger closes it, a Canvas touch only closes it, and it closes by itself when its trigger disappears. The single properties sheet and its button are removed.

- [x] A pure Action row model takes the core's sections, whether there is a Selection and the row width, and gives the ordered items and the open popover
- [x] Model tests: items for rectangle, arrow, line, freedraw and text (sections from a real `CanvasController`/`Editor`), a mixed Selection, and an empty row for hand/selection/eraser with nothing selected
- [x] Model tests: tap opens, tap on another switches, tap on the open one closes; Canvas touch closes and reports it swallowed, and is not swallowed when nothing is open; the popover closes when its trigger disappears and stays (with updated values) when it remains
- [x] Triggers: swatches 32×32 radius 5 with a 1 pt divider-coloured border (stroke with Excalidraw's hatch glyph, background with a checkerboard when transparent); icon triggers 32×32 radius 8; 6 pt apart; 44 pt hit areas; the open trigger has the checked fill
- [x] VoiceOver names the triggers (Stroke, Background, Properties, Text, Actions) and reads the swatches' colour names
- [x] The properties sheet is gone
- [x] XCUITest on the iPhone simulator: with a drawn (selected) rectangle, Stroke open, tap Properties switches in one tap; a Canvas tap only closes and the Element stays selected. Escape is not automatable (no XCUITest API; VoiceOver escape wired via `.accessibilityAction(.escape)`).
- [x] Checked by eye: iPhone portrait (Properties popover with a Selection) and landscape (`…` popover); Dark mode not inspected (the simulator ignores the appearance switch)

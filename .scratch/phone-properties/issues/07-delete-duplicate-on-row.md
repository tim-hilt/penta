# 07: Delete and Duplicate on wider Action rows

Spec: .scratch/phone-properties/spec.md
**ADRs:** none

**Blocked by:** 05 (Action row triggers and popovers)

**Status:** done

**What to build:** With a Selection on the phone, Delete moves out of the Actions (`…`) popover onto the Action row once the row is at least 374 pt wide, and Duplicate once it is at least 412 pt wide, as on excalidraw.com. In iPhone portrait (365 pt row) both stay in `…`; in landscape (450 pt row) both are on the row.

- [x] The Action row model places Delete and Duplicate by row width and removes them from the `…` popover when they are on the row
- [x] Model tests at 365, 374, 412 and 450 pt
- [x] The row buttons act on the Selection and VoiceOver names them
- [x] Checked by eye in iPhone landscape against `iphone-landscape-rect-selected.png` (simulator screenshot during the landscape UI test): Duplicate then Delete on the row, as on excalidraw.com; `…` shows only Layers

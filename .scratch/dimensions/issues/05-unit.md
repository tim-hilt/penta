# 05: Set and reset the Unit

Spec: .scratch/dimensions/spec.md
**ADRs:** ADR-0038, ADR-0006, ADR-0007

**Blocked by:** 03, 04

**Status:** done

**What to build:** While Dimensions are on, the main menu (the View menu on the Mac) offers "Set unit…" and "Reset unit". "Set unit…" is enabled only for exactly one selected Element or one Group. It opens a native alert with one decimal field, pre-filled with the current width (a line's or arrow's length) in the current Unit. Entering a value makes that measure read as the value. "Reset unit" returns to one Scene pixel per unit and is disabled while the Unit already is one Scene pixel. All Dimensions read in the Drawing's Unit. Each change is one undo step and reaches other Devices through Cloud Backing.

Prefactor first: the undo history today records Elements only. Extend a step so that it can also carry the `appState` Unit before and after, keeping the Selection behaviour of other steps.

- [x] Core prefactor: a history step can record and swap the Unit; tested by undo and redo through the Editor
- [x] Core: the Unit is `appState.pentaUnit` (Scene pixels per unit), absent until set and removed by reset; absent means one Scene pixel
- [x] Core: Editor queries report the current Unit, whether it can be set (one Element or one Group), and the Selection's measure in units
- [x] Core: setting from a value in units divides the measure, rejecting zero, negative and non-finite values; setting and resetting bump the revision and are one undo step each
- [x] Core: every Dimensions label divides by the Unit
- [x] Core: a Drawing never calibrated saves byte-for-byte as before; a merge of two Devices' files keeps the Unit as `appState` merges do
- [x] Exported through UniFFI
- [x] Apple: menu items visible only while Dimensions are on, with the enabled rules above; the alert validates the input

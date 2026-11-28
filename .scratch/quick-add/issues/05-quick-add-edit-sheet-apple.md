# 05: Quick Add in the edit sheet (Apple)

Spec: .scratch/quick-add/spec.md
**ADRs:** ADR-0021

**What to build:** The edit sheet's Title field is Quick Add. It starts from the saved Title with every Shortcut-like part Ignored, so opening a Task never changes it. The save after a typing pause stores Quick Add's Title without pending Shortcuts. On commit (Return, focus loss, closing the sheet) the Shortcuts apply: Tags are added, never removed, and a Priority Shortcut replaces the Priority; the Shortcut text leaves the field and the Priority picker and Tag list update. Changing the Priority picker Ignores a pending Priority Shortcut; one typed after it wins.

**Blocked by:** 03, 04

**Status:** done

- [x] Quick Add can start from a saved Title with everything Ignored, and editing inside such text clears the Ignore (tested)
- [x] Quick Add can Ignore the pending Priority (tested)
- [x] The store applies Title, Priority and added Tags of a commit in one write with one `updated` (tested)
- [x] The bindings expose the new operations
- [x] The edit sheet behaves as described for pause-save, commit and the picker
- [x] Model tests cover commit and the picker overriding a pending Priority Shortcut
- [x] `make check` passes

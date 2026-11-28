# 02: The "+" in Liquid Glass, above the tab bar, hidden under sheets

Spec: .scratch/ui-coherence/spec.md
**ADRs:** none

**What to build:** The floating "+" in every Context that creates Items is drawn with the system's prominent glass style tinted with the accent, sized to line up with the tab bar, and sits above the tab bar on iPhone. While a sheet covers its Context (New Task, a Task's sheet, Save Bookmark, Bookmark Details, a Filter's sheet) it is hidden, so it no longer glows through the sheet. Lists keep scrolling past their last row by the "+" row; the "n" key still triggers it. Spec stories 36–41.

**Blocked by:** 01

**Status:** done

- [x] The add-button modifier renders the glass prominent style on iOS; the Mac toolbar button is unchanged
- [x] The "+" never overlaps the tab bar on iPhone, in its full or minimised state
- [x] The modifier takes one flag for whether a sheet is shown; each presenter passes it, none hides the button on its own
- [x] With the Task sheet at medium height, no "+" is visible behind it (`make screenshot SCREEN=task`)
- [x] The last row of every list scrolls clear of the "+"
- [x] The `add-*` identifiers and the "n" shortcut keep working (existing UI tests pass)

# 10: New Task sheet: system buttons and Priority and Tags above the keyboard

Spec: .scratch/ui-coherence/spec.md
**ADRs:** none

**What to build:** The New Task sheet uses the system's cancel and confirm buttons; confirm is disabled while the Title is empty. On iPhone and iPad a toolbar above the keyboard holds a Priority button (the same menu as the Task sheet) and a Tags button (the Tag picker), each showing what the Task will get. A Priority picked there wins over an earlier Priority Shortcut and a later Shortcut wins over it; Tags picked there join the Shortcut Tags when the Task is added. The sheet still stays open, cleared and focused, after Add. Spec stories 72–77, 82.

**Blocked by:** 08

**Status:** done

- [x] Cancel and Add are `role: .cancel` and `role: .confirm` buttons
- [x] The keyboard toolbar shows Priority and Tags buttons with the picked values
- [x] Last action wins between the toolbar Priority and a Priority Shortcut (tested at the Quick Add or `TasksModelTests` seam where the rule lives)
- [x] An added Task has both the picked and the Shortcut Tags (UI test)
- [x] After Add the fields and the toolbar's picks are reset

## Comments

- `ToolbarItemGroup(placement: .keyboard)` showed nothing over the Title's editor (even a plain Button), so the bar is a bottom `safeAreaInset` on iOS, which rides above the keyboard.

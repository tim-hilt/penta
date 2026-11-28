# 02: Edit a Task

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0021

**What to build:** Tapping a row outside its circle opens a Task sheet where the user edits the Title, the plain-text Description and the Priority (P1–P4). The row's circle is coloured by Priority (P1 red, P2 orange, P3 blue, P4 grey), and the Description appears below the Title, faded, on one line and truncated. Properties that other tools added to a Task's file survive a save.

**Blocked by:** 01

**Status:** done

- [x] The store edits Title, Description and Priority, refusing an empty Title, and bumps `updated`
- [x] The Description is the file's body; unknown front-matter keys are kept on rewrite (tested)
- [x] Rows show the Priority-coloured circle and the faded, truncated Description; rows without one stay compact
- [x] Colours are system colours that work in light and Dark mode, checked with `make screenshot`

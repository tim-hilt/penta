# 11: Tag suggestions as chips above the keyboard

Spec: .scratch/ui-coherence/spec.md
**ADRs:** none

**What to build:** On iPhone and iPad, while an `@` word is typed in Quick Add (New Task, New Subtask, the Task sheet's Title), the matching Tags show as chips in the keyboard toolbar, in Relevance order with "Create Tag" last, instead of a list in the sheet, so the Description stays put. Picking a chip completes the `@` word as the list did; arrow keys, Return and Escape work as before with a keyboard. The Mac keeps the list below the Title. Spec stories 78–81, 83, 84.

**Blocked by:** 10

**Status:** done

- [x] The Quick Add field exposes its suggestions and pick action; the rules stay in the core's `TaskQuickAdd`
- [x] On iOS no suggestion list grows inside the sheet; chips show in the keyboard toolbar
- [x] Picking a chip, or Return on the selected one, completes the `@` word (UI test)
- [x] New Subtask's field shows the same chips
- [x] The Mac's in-sheet list is unchanged; its tests pass

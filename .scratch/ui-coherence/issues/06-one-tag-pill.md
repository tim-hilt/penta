# 06: Tags as pills everywhere

Spec: .scratch/ui-coherence/spec.md
**ADRs:** ADR-0023

**What to build:** A Tag is shown the same way wherever it is listed: a pill in its Tag Color, readable with Default Tag Color. Task rows show their Tags as one line of pills cut off at the end, so two Tags never read as one; Bookmark rows, the Task sheet's Tags and the Note editor's Tag line use the same pill. Spec stories 29–31.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] The Tag pill moves out of the Tasks Context to the shared views, and is the only Tag rendering in Task rows, Bookmark rows, the Task sheet and the Note editor
- [x] Default Tag Color renders `.secondary`, not `.tertiary`
- [x] A Task row with many Tags stays on one line, its pills cut off at the end
- [x] `make screenshot SCREEN=tasks` in light and dark reviewed
- [x] Existing UI tests pass

# 10: Bold and italic code in the Quick Add field on Apple

Spec: .scratch/fonts/spec.md
**ADRs:** ADR-0028

**Blocked by:** None (can start immediately)

**Status:** needs-triage

**What to build:** Code in the Quick Add field is set in Hack, but within bold or italic text, or in the Task sheet's semibold Title, it stays regular. The field is a SwiftUI `TextEditor`, which draws neither stroke nor obliqueness and finds no bold or italic Hack; `CodeFont.Renderer`, which synthesises them for `TitleText`, only draws `Text`.

- [ ] Bold and italic code in the Quick Add field look bold and slanted, as in `TitleText`

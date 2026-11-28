# 04: Lists continue on Return, and indent with Tab

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0028

**Status:** done

**Blocked by:** 02, 03

**What to build:** Core edits for **Return at a position** and **indent or outdent a range**. Both editors route Return, Tab and Shift-Tab through them.

- [x] Core tests: `- ` and `N. ` continue at the same indentation (`3.` → `4. `), Return on an empty item removes its marker, Return elsewhere is a plain line break, indent and outdent by two spaces over a multi-line range, outdent at column 0 does nothing
- [x] Apple `MarkdownEditor` and the web editor use them, with undo working
- [x] `make check` passes

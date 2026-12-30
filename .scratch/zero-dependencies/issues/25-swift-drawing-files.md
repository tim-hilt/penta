# 25: Drawing files and colors use our Swift bindings

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0007, ADR-0017

**What to build:** Everything about Drawings outside the Editor goes through the generated bindings: Image Files, Disk Files, Item IDs, the palette, dark mode colors, Shortcuts and importing images.

**Blocked by:** 16

**Status:** in-review

- [x] These functions and their types move; their `uniffi` declarations and mirrors are gone, except types the Editor still shares, which are marked for ticket 26
- [x] Large Drawings and PNGs cross with no more copies than today
- [x] `make check`, `make test` and the affected tests of `make test-ios` pass

## Comments

- Drawing files, Image Files, Disk Files, Item IDs, the palette, dark mode colors, Shortcuts and importing images are on the generator (`drawing_files.bind`, `drawing_colors.bind`, `shortcuts.bind`); their `uniffi` declarations are gone. Item IDs and Drawing names were done by ticket 16.
- Shared with the Editor, still `uniffi` and marked for ticket 26: `Modifiers`, `Tool`, `Command`, `ZOrder`, `Alignment`, `Distribution`, `ImageFile`. `Shortcut` holds them, so they are declared again as `Shortcut*` types (and `DrawingFileError` for `LoadError`), converted in `KeyboardShortcuts.swift`; ticket 26 drops the prefixes and conversions.
- Bytes are borrowed from the buffer, so Drawings and PNGs cross with one copy fewer than with `uniffi`.
- Tests: `make check` (web CGI test skipped, Docker not running), `make test`, and the Drawing-file, image, Shortcut and palette tests on the iOS simulator pass.

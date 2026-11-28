# 05: Manage Tags and Tag Colors (web)

Spec: .scratch/manage-tags/spec.md
**ADRs:** ADR-0014, ADR-0023

**What to build:** The web app's Settings get a Tags section whose "Manage Tags" opens a subpage with a back button. It lists every Tag alphabetically in its Tag Color, or "No Tags". Each row has a color input and a Default button. Task rows and the Task details draw each Tag in its Tag Color, on one line.

**Blocked by:** 02

**Status:** done

- [x] The wasm bindings expose the Tags API: list, set Tag Color, reset to Default, and each Task's Tags with their Tag Colors
- [x] Tag suggestions come from the Tags
- [x] The Settings dialog's Tags section opens the subpage, and back returns to Settings
- [x] Rows have the Tag in its Tag Color, an `<input type="color">` and a Default button
- [x] Task rows draw each Tag in its own span and Tag Color; the Task details do too
- [x] Model tests (Vitest, against the real wasm) cover listing, setting and resetting Tag Colors

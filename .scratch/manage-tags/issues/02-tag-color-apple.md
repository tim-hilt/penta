# 02: Tag Color (Apple)

Spec: .scratch/manage-tags/spec.md
**ADRs:** ADR-0023

**What to build:** Tapping a Tag on the Manage Tags page opens the system color picker, and the picked Tag Color is shown immediately: in the list, in Task rows and in the Task details. A "Default" choice resets the Tag to the standard grey, which adapts to Dark mode; a picked Tag Color is used as picked in Light and Dark mode. Rows keep their Tags on one line, by name, without chips.

**Blocked by:** 01

**Status:** in-review

- [x] The Tags module sets a Tag Color (`#rrggbb`) and resets it to Default, bumping the Tag's `updated` (tested)
- [x] The bindings carry Tag Colors as `#rrggbb`, or none for Default, and give each listed Task's Tags with their Tag Colors
- [x] Each Manage Tags row is a color picker labelled with the Tag in its Tag Color, with a Default control
- [x] Task rows draw each Tag in its Tag Color, on one line; Default is the tertiary grey
- [x] The Task details draw each Tag row's text in its Tag Color
- [x] A Tag Color change shows immediately in an open Tasks list
- [x] Model tests cover setting and resetting a Tag Color
- [ ] Checked by eye in Light and Dark mode with `make screenshot` (iPhone Light checked: Default Tags grey on one line; picking a color and Dark mode not seen, as the screenshot can't drive the picker)

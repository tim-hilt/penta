# 12: iPhone and iPad: pull down to open

Spec: ../spec.md
**ADRs:** ADR-0001

**Status:** in-review

**Blocked by:** 07

**What to build:** On a Context's first screen scrolled to the top, pulling down past a threshold opens the Command Menu, with a haptic tick at the threshold. A list not at the top scrolls as usual; inside a Note, Task sheet, Drawing or the Reader the pull does nothing new. On iPhone the menu is a full-screen layer, field on top, results above the keyboard, keyboard up.

- [x] Pull at the top opens the menu, with the haptic at the threshold
- [x] Pull not at the top only scrolls
- [x] No pull-to-open inside a Note, Task sheet, Drawing or the Reader
- [x] iPhone shows the full-screen layer with the keyboard up; iPad the panel
- [x] UI test on iPhone: the pull opens the menu only at the top of the list (under a minute)
- [x] Checked by eye with `make screenshot DEVICE=iphone`, light and Dark
- [x] make check passes

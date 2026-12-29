# 08: Pick a text's Font on Apple

Spec: .scratch/fonts/spec.md
**ADRs:** ADR-0048, ADR-0006, ADR-0013, ADR-0007

**Blocked by:** 06

**Status:** ready-for-agent

**What to build:** On the Mac, iPad and iPhone, the Properties panel has a "Font" row above "Font size" with three buttons: Hand-drawn, Normal and Code. On the phone it is in the `Tт` popover. It sets the Font of the selected texts and Labels, of the text being edited, or of the next text. New texts are Hand-drawn until another Font is picked.

The core gets the Font as a property that applies wherever font size does. Setting it writes `fontFamily` (5, 6 or 8) and Excalidraw's line height for it, then refits the text.

- [ ] Core: the next text has the picked Font, Hand-drawn by default, and it stays for the texts after it
- [ ] Core: it changes selected texts, and the Labels of selected shapes and arrows
- [ ] Core: it changes the text being edited, seen at once
- [ ] Core: the box fits afterwards; a Label wraps again and grows its shape if needed
- [ ] Core: it is one undo step
- [ ] Core: a text that already has the Font isn't changed, so picking Code leaves a Cascadia text's family alone
- [ ] Core: the properties give the Selection's Font, or none where it is mixed
- [ ] The three buttons have icons as on excalidraw.com, show the chosen Font and say their names to VoiceOver
- [ ] New strings are localised as the others are
- [ ] Font sizes are the same numbers in every Font
- [ ] Core tests at the Editor; the row tested in process with `AppHarness`
- [ ] A Drawing with all three Fonts opens on excalidraw.com with hand-drawn, sans and code texts
- [ ] Checked by eye with `make screenshot` on mac, ipad and iphone

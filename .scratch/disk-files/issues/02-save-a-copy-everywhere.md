# 02: Save a Copy… everywhere

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0003

**What to build:** Today's Save As… becomes Save a Copy…, a one-off copy of the open Drawing, on ⌘S (Ctrl+S on the web). In Chromium it opens a save picker starting in Downloads with the Drawing's name filled in and editable; in Safari and Firefox it downloads under the Drawing's name, as now. On Apple it is the existing file exporter, renamed and moved to ⌘S.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Web main menu and Apple menus (main menu, Mac menu bar) say Save a Copy…
- [ ] Chromium: the picker starts in Downloads, suggests `<Drawing name>.excalidraw`, and the chosen name and folder are used
- [ ] Cancelling the picker does nothing
- [ ] Safari and Firefox: a download named after the Drawing
- [ ] Web: ⌘S/Ctrl+S runs Save a Copy… while a Drawing is open, instead of the browser saving the page; elsewhere the browser's behaviour is unchanged
- [ ] Mac: ⌘S runs Save a Copy…
- [ ] The written copy is not tied to the Drawing: later edits don't reach it

# 01: Dark Canvas follows the system appearance

Spec: .scratch/dark-mode/spec.md
**ADRs:** ADR-0010, ADR-0008, ADR-0007

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** When the system is in dark mode, the open Drawing's Canvas looks like excalidraw.com's dark theme: Element colours and the Canvas background go through Excalidraw's dark-mode colour transform (`applyDarkModeFilter`), and raster images stay unchanged. The core owns the transform as a pure function and reports display colours when the `Editor`'s dark-mode setting is on. The client sets that setting from the system appearance and updates it live. Dark mode never changes the file or a PNG export. The chrome may look wrong until ticket 03; this ticket only removes the forced light appearance.

- [x] Core: a pure colour transform matching `applyDarkModeFilter` (invert 93 %, hue-rotate 180°, Excalidraw's rounding and clamping, alpha kept, "transparent" stays transparent), tested test-first against a table of values computed with Excalidraw: palette colours, black, white, `#1e1e1e`, short hex, alpha, CSS names
- [x] Core: the `Editor` has a dark-mode setting, off by default; with it on, `geometry()` part colours are transformed and outline arrowheads are filled with the transformed Canvas colour; with it off, nothing changes
- [x] Core: toggling dark mode regenerates geometry once (the geometry cache resets as it does for a background change); afterwards geometry is cached as before
- [x] Core: a new query reports the Canvas background display colour (`viewBackgroundColor`, transformed in dark mode, including custom backgrounds)
- [x] Core: `export()`, Properties panel values and the saved Scene JSON are identical with dark mode on and off
- [x] The setting, the query and the transform are exported through UniFFI (ADR-0007)
- [x] Renderer: the frame is cleared to the background colour the core reports, not the hard-coded white (`CanvasRendererTests`); raster images are drawn as they are
- [x] Client: the forced light appearance is removed; the Canvas follows the system appearance and switches live without reload, keeping Selection, Text view and undo history
- [x] PNG export made in dark mode matches the light export (`PNGExportTests`)
- [x] `make check` passes
- [x] The sample Drawing in dark mode looks as excalidraw.com's dark theme shows it (checked by eye on an offscreen render of the Canvas: `#121212` paper, `#d3d3d3` ink; `make screenshot` cannot run headless, and the iOS 27 simulator ignores `simctl ui appearance dark`)

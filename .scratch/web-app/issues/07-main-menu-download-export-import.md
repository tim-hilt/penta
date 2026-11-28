# 07: Main menu: download, export, import and pen-only drawing

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0003, ADR-0010

**Blocked by:** 06

**Status:** done

**What to build:** From the open Drawing's main menu the user downloads the Drawing as the stored `.excalidraw` file, exports PNG of the Drawing or the Selection with or without background (remembered as on Swift), and turns pen-only drawing on or off. In the Gallery the user opens `.excalidraw` files with a file picker or by dropping them; a file the app cannot read is reported.

- [x] Main menu ported from the native app's
- [x] `.excalidraw` download is the stored file byte for byte, named after the Drawing
- [x] PNG export ported from `PNGExport` with scope and background options
- [x] Pen-only drawing setting: with it on, only `pointerType == "pen"` draws and fingers pan, as the core's pencil-only rule says
- [x] Import through a file picker and drag-and-drop adds a Drawing with a distinct name; unreadable files show an error
- [x] Browser tests ported from `PNGExportTests`; Node tests for import naming and errors

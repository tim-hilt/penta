# 12: Keyboard shortcuts and clipboard

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0006

**Blocked by:** 11

**Status:** done

**What to build:** The native app's keyboard shortcuts work, with ⌘ on Apple devices and Ctrl elsewhere, and shortcuts the app uses act on the Canvas instead of the browser (e.g. zoom, select all). Copy, cut and paste use Excalidraw's clipboard format, so Elements move between the web app, excalidraw.com and the native app; pasting an image inserts it.

- [x] Shortcuts from the core's shortcut list, ported from `KeyboardShortcuts`, with the primary modifier chosen by platform
- [x] Async Clipboard API, ported from `CanvasClipboard`; paste of images through the image insertion of ticket 11
- [x] Node tests ported from `KeyboardShortcutsTests` and `ClipboardTests`

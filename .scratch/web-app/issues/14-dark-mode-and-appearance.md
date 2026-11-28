# 14: Dark mode and Appearance

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0010

**Blocked by:** 06, 09

**Status:** done

**What to build:** Settings, opened from the Gallery's gear, offers the Appearance (System, Light, Dark), kept per Device. In Dark mode the Canvas, the chrome and the Gallery are dark as on the native app, with the Canvas looking like excalidraw.com's dark theme; with System it follows the OS live without losing the Selection, Text view or undo history. Dark mode never changes the file or a PNG export.

- [x] Settings screen ported from the Swift `SettingsView` (Appearance only)
- [x] Appearance stored in the browser's local storage; System follows `prefers-color-scheme` live
- [x] Core dark-mode setting driven by it; chrome colours ported from `ChromeColors`
- [x] Thumbnails cached per appearance
- [x] Node tests ported from `AppearanceTests`/`ChromeColorsTests`; browser tests that a PNG exported in Dark mode matches the light one and thumbnails differ per appearance

# 03: Dark chrome

Spec: .scratch/dark-mode/spec.md
**ADRs:** ADR-0010, ADR-0008

**Blocked by:** 01 (Dark Canvas follows the system appearance), which removes the forced light appearance

**Status:** in-review

**What to build:** In dark mode, the chrome around the Canvas and the Gallery uses Excalidraw's dark-theme colours instead of the light ones: islands, controls, checked states, glyphs, disabled states and the Properties panel. System-provided UI (Context menu, Mac Edit/Arrange menus, window chrome, sheets) follows the system.

- [x] Every hand-picked chrome colour has a dark variant taken from Excalidraw's dark theme (`theme.scss` dark block: island `#232329`, surfaces, accent `#b4b0ff`, glyphs)
- [x] Disabled controls (e.g. undo/redo) stay legible but dimmed in dark mode
- [x] The Gallery (background, cells, titles, buttons) is dark in dark mode
- [x] Context menu, Mac menus and window follow the system appearance
- [x] Light appearance looks exactly as before
- [ ] Checked by eye with `make screenshot DEVICE=mac|ipad|iphone` in both appearances, compared with excalidraw.com (review: the toolbar and colour swatches were checked on offscreen SwiftUI renders in both appearances and match; whole screens, the Gallery and disabled controls still need a look on a display, as `make screenshot` cannot run headless and the iOS 27 simulator ignores `simctl ui appearance dark`)

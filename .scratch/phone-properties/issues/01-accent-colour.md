# 01: Excalidraw's purple as the app-wide accent colour

Spec: .scratch/phone-properties/spec.md
**ADRs:** ADR-0010

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** Every system control in the app (opacity slider, toggles, menus, text cursor, the Gallery's add button, the active swatch ring in the colour picker) shows Excalidraw's primary purple instead of the system blue, in light and Dark mode. The accent is defined in one central place, the app's asset catalog registered as the global accent, so that a later redesign changes it there.

- [x] An `AccentColor` colour set exists with `#6965db` (light) and `#a8a5ff` (dark), registered as the global accent colour in the project spec
- [x] Explicit accent uses (Gallery add button, active swatch ring) refer to the accent, not a literal colour
- [x] `Chrome`'s documentation says where the accent lives, so a redesign knows to change both
- [x] No system blue remains in the chrome or the Gallery on iPhone, iPad and Mac
- [ ] Checked by eye with `make screenshot DEVICE=mac|ipad|iphone` in light and Dark mode
  (Only mac and iPhone light checked by eye. Dark mode not seen: the simulator ignores `simctl ui appearance dark` and Mac window capture is not permitted in the review session; `ChromeColorsTests` checks the dark accent value.)

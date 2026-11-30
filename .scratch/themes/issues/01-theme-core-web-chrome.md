# 01: Theme core and the provided Themes on web chrome

Spec: ../spec.md
**ADRs:** ADR-0038

**Status:** in-review

**Blocked by:** None (can start immediately)

**What to build:** The Theme model, the derivation (mix percentages defined once, ADR-0038), the 11 provided Themes plus Excalidraw, and a minimal Theme picker in Settings. Choosing a Theme recolours the web chrome through the existing tokens; the choice is kept per Device.

- [x] Derived steps match known values; Excalidraw's colours are unchanged
- [x] Unknown or missing choice shows Excalidraw
- [x] Choosing a Theme recolours the chrome in Light and Dark, form controls included
- [x] Contrast test over every provided variant (4.5:1) reports failures without changing colours (text passes; destructive-red findings in 09)
- [x] make check passes

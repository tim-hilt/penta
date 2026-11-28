# 03: Prefactor: reusable Properties panel groups and a standalone colour picker

Spec: .scratch/phone-properties/spec.md
**ADRs:** none

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** Make the phone popovers easy to build. The Properties panel's groups (fill, stroke width, stroke style, sloppiness, edges, opacity, font size + text align, layers, actions) become views that can be placed on their own, and the full colour picker (palette grid, shades, hex code field) becomes its own view, separate from the colour row with its top picks. The desktop panel is assembled from these pieces. No visible or behavioural change.

- [x] Each group can be shown on its own, given the controller and the current panel state
- [x] The full colour picker can be shown without the top-picks row; the desktop colour row opens it inline as before
- [x] The desktop panel looks and behaves exactly as before (compare `make screenshot DEVICE=mac` before and after)
- [x] The phone sheet still works until ticket 05 replaces it
- [x] `make check` and the existing app tests stay green

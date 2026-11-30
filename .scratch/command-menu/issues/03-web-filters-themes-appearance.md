# 03: Web: Filters, Themes and Appearance

Spec: ../spec.md
**ADRs:** ADR-0014, ADR-0025, ADR-0038 (themes-are-two-colours-per-variant)

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** Each Filter (by Title), each Theme (Custom Themes included) and the Appearances System, Light and Dark are Commands. A Filter Command switches to Tasks and shows that Filter. Moving the selection onto a Theme or Appearance previews it live; Return keeps it as the same per-Device setting Settings shows; Escape, closing, or moving away brings the previous one back. On touch, the first tap previews and a second tap on the same row keeps it. The current Theme and Appearance are marked.

- [ ] Core tests: Filter, Theme and Appearance rows found by name, current ones marked
- [ ] Preview never persists; only keeping does
- [ ] Escape, closing and moving away each revert the preview
- [ ] Touch: first tap previews, second tap keeps, closing without it reverts
- [ ] Model tests for preview and revert
- [ ] make check passes

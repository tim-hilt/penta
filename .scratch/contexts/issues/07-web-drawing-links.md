# 07: Web links to Drawings

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0014

**Blocked by:** 05, 06

**Status:** done

**What to build:** Each open Drawing has its own address, `/drawings/<id>`. Opening one pushes a History entry, back closes it, and a link opens it directly, also on first visit and offline. A link to an Item ID the Device doesn't have shows the Drawings Gallery and replaces the History entry. Renaming a Drawing keeps its link.

- [x] `/drawings/<id>` opens that Drawing; closing goes back to `/drawings`
- [x] Back and forward open and close Drawings
- [x] Unknown Item IDs land on the Gallery
- [x] Links survive a rename
- [x] Covered by the navigation module's Vitest tests

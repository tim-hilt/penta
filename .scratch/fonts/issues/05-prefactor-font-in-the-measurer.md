# 05: Prefactor: the core tells clients each text's Font

Spec: .scratch/fonts/spec.md
**ADRs:** ADR-0048, ADR-0007, ADR-0008, ADR-0014

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

**What to build:** Nothing changes for the user. The core gets a `Font` (Hand-drawn, Normal, Code), read from `fontFamily`: 2, 6, 7, 9 and 10 are Normal, 3 and 8 Code, all others Hand-drawn. The `TextMeasurer` port takes the Font as well as the size. Text lines in the geometry and the Text view's description carry the Font instead of the family number, so clients never see Excalidraw's numbers.

Both clients follow, and still measure and draw every Font in Excalifont until tickets 06 and 07.

- [ ] The mapping lives in one place in the core, tested for every known family, unknown ones and a missing one
- [ ] The measurer gets the Font of the text measured, tested with a double that gives each Font its own width
- [ ] Baselines and line heights keep using Excalidraw's metrics for the saved family
- [ ] Loading and saving a Drawing leaves every `fontFamily` as it was
- [ ] The Apple and web bindings carry the Font; no client code reads a family number
- [ ] No reference picture changes

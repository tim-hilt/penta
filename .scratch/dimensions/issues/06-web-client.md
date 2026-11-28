# 06: Dimensions and Unit in the web app

Spec: .scratch/dimensions/spec.md
**ADRs:** ADR-0014, ADR-0008, ADR-0010

**Blocked by:** 02, 05

**Status:** done

**What to build:** The web app has the same Dimensions and Unit as the Apple apps. A "Show dimensions" checkbox item in the main menu is stored in `localStorage`. While it is on, "Set unit…" (a prompt with the same validation and pre-fill) and "Reset unit" appear. The Canvas draws the Dimensions lines and system-font labels at a constant screen size and fades them out as ticket 02 does.

- [x] The Dimensions setting and output and the Unit calls are exported through the hand-written web bindings; covered in `Core.test.ts`
- [x] `DrawingSettings` stores and restores the Dimensions setting per editor; covered in `DrawingSettings.test.ts`
- [x] `MainMenu` has the checkbox and the two Unit items with the visibility and enabled rules of ticket 05
- [x] The renderer draws the Dimensions geometry over the overlay and the labels in the system font, centred on their anchors and turned by their angle
- [x] Fade-out of about 0.4 s, back at full strength when a new gesture starts during it
- [x] Checked in the browser with Playwright

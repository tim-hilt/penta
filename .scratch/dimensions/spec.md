# Dimensions

Status: ready-for-agent
**ADRs:** ADR-0038, ADR-0006, ADR-0008, ADR-0010, ADR-0003, ADR-0007, ADR-0014

## Problem Statement

When I resize or draw an Element, I can't tell how big it is. I can't make two boxes the same size or draw a line of a given length without guessing. Sizing by eye is also unreliable across Devices, because zoom and screen size change how big things look. And even if I could read Scene pixels, numbers like "243.7" don't match what I'm drawing, such as a room plan in metres or a part in centimetres.

## Solution

An optional, per-Device setting **Show dimensions** in the main menu (the View menu on the Mac). While it is on, resizing or drawing an Element shows subtle **Dimensions** beside it:
- a box Element shows its width and height along its own sides;
- a line or arrow shows its length along its path;
- several Elements or a Group show one pair for their box.

The numbers are unitless with two decimals ("11.40"), in the Drawing's **Unit**. They appear at once and fade out shortly after the pointer lifts. They are never part of the Drawing, its exports or its thumbnails.

The Unit belongs to the Drawing and is one Scene pixel by default. The user sets it by selecting one Element or Group and giving its width (or a line's length) in units. All Dimensions in that Drawing then read in those units, on every Device.

## User Stories

1. As a user, I want to turn Dimensions on in the main menu, so that I see sizes only when I need them.
2. As a user, I want Dimensions off by default, so that the Canvas stays as clean as excalidraw.com's.
3. As a user, I want my choice kept on this Device across launches and Drawings, so that I don't turn it on again each time.
4. As a user with several Devices, I want each Device to keep its own choice, so that turning Dimensions on for the iPad doesn't clutter the phone.
5. As a Mac user, I want "Show Dimensions" in the View menu, next to Appearance, so that I find it where the Mac keeps display settings.
6. As an iPhone, iPad or web user, I want "Show dimensions" in the main menu at the top right, so that it sits beside the other Drawing settings.
7. As a user resizing a rectangle, diamond, ellipse, image or text by a transform handle, I want its width and height shown while I drag, so that I can size it precisely.
8. As a user drawing a shape by dragging, I want its width and height shown while I drag, so that it starts at the size I want.
9. As a user drawing a line or arrow, I want its length shown while I drag, so that I can draw it to length.
10. As a user dragging a Point handle (moving a point or adding one from a middle handle), I want the line's length shown, so that I can adjust it to length.
11. As a user resizing a line or arrow by its box, I want its length shown, so that I see what changes.
12. As a user resizing several Elements or a Group together, I want one width and height for the Selection's box, so that the Canvas isn't cluttered with numbers.
13. As a user resizing a rotated Element, I want its own width and height, drawn along its rotated sides, so that the numbers match the Element and not its upright box.
14. As a user, I want a curved line's length measured along the curve, so that the number matches what I see.
15. As a user, I want a closed polyline's length to be its perimeter, so that I can measure outlines.
16. As a user moving or rotating Elements, I want no Dimensions, so that only resizing and drawing are about size.
17. As a user, I want width shown below and height to the left of a box, outside it, with thin lines and end ticks, so that they read like a technical drawing without covering the Element.
18. As a user, I want a line's length as one plain label near the middle of its path, offset to one side, so that it doesn't cover the line.
19. As a user, I want Dimensions in a small system font and the overlay colour at reduced opacity, so that they are subtle and clearly not part of the Drawing.
20. As a user zooming in or out, I want Dimensions to stay the same size on screen, so that they stay readable and never get in the way.
21. As a user, I want the numbers independent of zoom and Device, so that an Element 10 units long reads 10 units everywhere.
22. As a user in Dark mode, I want Dimensions in the dark overlay colours, so that they are visible on the dark Canvas.
23. As a user, I want every number with exactly two decimals ("240.00", "11.40"), so that numbers are consistent and line up.
24. As a user working fast, I want Dimensions to fade out over about 0.4 s after the pointer lifts instead of vanishing, so that quick successive resizes don't flicker.
25. As a user starting another resize during the fade, I want Dimensions back at full strength at once, so that there is no flicker between gestures.
26. As a user, I want Dimensions never in PNG exports, Gallery thumbnails or the file, so that they are only a guide while editing.
27. As a user, I want to set the Drawing's Unit by selecting one Element and typing its width in units, so that Dimensions read in the units of my task without me knowing about Scene pixels.
28. As a user, I want a selected line or arrow to calibrate by its length instead, so that I can draw a scale bar and calibrate on it.
29. As a user, I want a selected Group to calibrate by its box's width, so that calibration matches what Dimensions show for it.
30. As a user, I want the "Set unit…" field pre-filled with the current width (or length) in the current Unit, so that I see what I am changing.
31. As a user, I want "Set unit…" disabled unless exactly one Element or one Group is selected, so that it's clear what it measures.
32. As a user, I want "Set unit…" to reject zero, negative or non-numeric values, so that the Unit is never nonsense.
33. As a user, I want "Reset unit" to go back to one Scene pixel per unit, so that I can undo a calibration without remembering the old one.
34. As a user, I want "Reset unit" disabled while the Unit is already one Scene pixel, so that the menu shows what's possible.
35. As a user, I want "Set unit…" and "Reset unit" only while Dimensions are on, so that the menu stays lean when I don't use them.
36. As a user, I want setting or resetting the Unit to be one undo step, so that a mistaken calibration is undone like any edit.
37. As a user with Cloud Backing, I want a Drawing's Unit on every Device, so that it reads the same everywhere.
38. As a user, I want a Drawing that has never been calibrated to stay unchanged on disk, so that turning Dimensions on doesn't touch my files.
39. As a user opening a Drawing saved by excalidraw.com, I want it to read at one Scene pixel per unit, so that missing calibration is harmless.
40. As a VoiceOver user, I want the final width and height (or length) announced when a resize ends while Dimensions are on, so that I can size Elements without seeing the numbers.
41. As a user, I want Dimensions to behave the same with finger, Pencil and mouse, so that every input reads alike.
42. As a web user, I want the same Dimensions, numbers and Unit as on the native apps, so that a Drawing reads the same in the browser.

## Implementation Decisions

- **The core owns what Dimensions show** (ADR-0006, ADR-0008). The Editor gets:
  - a Dimensions setting the client restores and stores per Device, like Pencil-only drawing, but never decided by the core;
  - an output with the current Dimensions, present only while a resize, a drag-to-draw or a Point-handle drag runs with the setting on.

  The output carries:
  - overlay-style geometry for the dimension lines and end ticks, in Scene coordinates and made for one zoom like the overlay, so its revision follows the overlay's;
  - one or two labels, each with its text already formatted, an anchor point in Scene coordinates and an angle.

  Formatting lives in the core (two decimals, `.` as separator) so that every client shows the same string.
- **Labels are drawn by the clients in the system font**, not as Scene text lines (which are Excalifont). The core gives the anchor and the angle; clients size the label at a constant screen size and centre it on the anchor. Colours come from the overlay's theme colours in light and dark (ADR-0010) at reduced opacity.
- **The fade is the client's.** The core has no timers. When the Dimensions output goes away, the client keeps drawing the last Dimensions and fades them out over about 0.4 s. When an output appears during the fade, it replaces the fading one at full opacity. Nothing is animated on appearance.
- **Measuring:**
  - box Elements: their unrotated `width` and `height`, drawn along their rotated sides;
  - several Elements or a Group: the Selection's transform box;
  - lines and arrows: the length of their clean path (not the sketched stroke), along curves for rounded lines, segment by segment for elbow arrows, including the closing segment of a closed polyline.

  Values in Scene pixels are divided by the Unit.
- **Placement:**
  - box Dimensions sit a fixed screen distance outside the box: width below and height to the left, relative to the Element's own rotation;
  - a line's label sits at the middle of its path length, offset a fixed screen distance to the side, with no dimension line.
- **The Unit** is stored as `appState.pentaUnit` (Scene pixels per unit) and written only once set; "Reset unit" removes it (ADR-0038). Cloud Backing already merges `appState` key by key, and the core already saves unknown `appState` keys unchanged. The Editor gets:
  - the current Unit;
  - whether it can be set, meaning the Selection is one Element or one Group;
  - the Selection's current measure in units, for pre-filling the dialog;
  - setting the Unit from a value in units for the Selection's measure (rejecting values that aren't finite and above zero);
  - resetting it.

  Setting and resetting bump the revision so that clients save.
- **Undo covers the Unit.** The history today records Elements only. It is extended so that a step can also carry the `appState` Unit before and after, and setting or resetting the Unit is one such step. The Selection comes along as with any step.
- **Bindings:** the new Editor API goes through the UniFFI bindings (ADR-0007) and the hand-written web bindings (ADR-0014).
- **Clients:**
  - Apple: a "Show dimensions" toggle and the two Unit items. These go in the main menu on iPad and iPhone and in the View menu on the Mac (`CanvasCommands`). "Set unit…" opens a native alert with one decimal field.
  - Web: a menu-item checkbox and the two items in `MainMenu`, with the setting stored through `DrawingSettings` in `localStorage`.
  - Every renderer draws the Dimensions geometry with the overlay and the labels on top.
- **VoiceOver:** when Dimensions go away at the end of a gesture, the Apple client announces the last labels ("width 11.40, height 10.90" or "length 11.40").

## Testing Decisions

- Test external behaviour through the **Editor's public API**, the one seam for nearly all of the logic. Feed pointer events (recorded sequences, as the existing editor tests do), then assert on the Dimensions output, the Unit and the saved bytes. Don't reach into the measuring helpers.
- Rust tests, in the source files:
  - which gestures produce Dimensions and which don't (resize, drag-to-draw, Point-handle drag versus move, rotate, tap);
  - nothing while the setting is off;
  - box values for plain and rotated Elements, one pair for several Elements or a Group;
  - line lengths, straight, curved, elbow and closed;
  - two-decimal formatting;
  - label anchors at two zooms (same screen offset);
  - Dark-mode colours;
  - setting from an Element, a line and a Group, with invalid values rejected;
  - reset;
  - undo and redo of the Unit;
  - `pentaUnit` absent until set and removed by reset;
  - a merge of two Devices' Units;
  - exports and the Scene geometry never containing Dimensions.
- Prior art:
  - the editor's existing pointer-sequence tests for transforms and Point handles;
  - the overlay tests for zoom-constant offsets and Dark-mode colours;
  - the `scene.rs` round-trip test that keeps unknown `appState` keys;
  - the `merge.rs` `appState` tests.
- Web: extend `DrawingSettings.test.ts` (setting stored and restored per editor, as for Pencil-only drawing) and `Core.test.ts` (the bindings expose the Dimensions output and the Unit calls).
- Apple: a settings test beside `PencilOnlyDrawingTests` using `IsolatedSettings`. Check the look by eye with `make screenshot` on each device.

## Out of Scope

- A grid, or snapping to round numbers or the Unit.
- Units with names (cm, m) or conversions; numbers stay unitless.
- Dimensions while moving (positions) or rotating (angles).
- Per-segment lengths of a line, distances between Elements, area.
- Editing a size by typing into a Dimension (no stats panel).
- Keeping the Unit in Drawings saved by excalidraw.com.
- Calibrating by height.

## Further Notes

- Q24 (the VoiceOver announcement) was not explicitly confirmed. User story 40 follows the recommended answer; drop it if unwanted.
- Glossary terms: **Dimensions** and **Unit** in the Drawings glossary.

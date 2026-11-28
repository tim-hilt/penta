# Properties on the phone: Action row popovers

Status: ready-for-agent
**ADRs:** ADR-0013, ADR-0006, ADR-0010

## Problem Statement

On an iPhone, the Properties panel opens as one sheet holding every property group. At the medium height it doesn't fit, so the user has to swipe it up to reach opacity, layers and actions. Once swiped up, it covers almost the whole Canvas, so the user can't see the effect of a change. Its spacing is uneven: the colour rows stretch across the full width while the option buttons stay packed on the left. On excalidraw.com's phone layout, each concern (stroke colour, background colour, style properties, text, actions) has its own small popover above the bottom bar, which looks tidier and keeps the Element in view.

Across the app, system controls (the opacity slider, toggles, menus, the text cursor, the Gallery's add button, the active swatch ring) use the system's strong blue accent. It clashes with Excalidraw's subtle purple that the rest of the chrome uses.

On the desktop layout, the Properties panel starts 60 pt below the toolbar's top edge even when the toolbar doesn't need that room, which wastes vertical space.

## Solution

On the phone, the Action row above the toolbar gets one trigger per concern: a Stroke swatch, a Background swatch, Properties (sliders), Text size/align (`Tт`) and Actions (`…`). Which triggers appear depends on what the core says applies to the armed Tool or the Selection. Each trigger opens a popover that looks like excalidraw.com's: a white island with a pointer tip toward its trigger, as wide as its content and sitting just above the Action row. A popover stays open while its options are tapped, so the user can see each change on the Canvas. Tapping another trigger switches popovers in one tap. Any touch on the Canvas only closes the popover and never reaches the Canvas, so closing a popover can never change or lose the Selection (ADR-0013). The colour popovers show the full picker at once: the palette grid, the shades and the hex code. On wider Action rows (iPhone landscape), Delete and Duplicate sit directly on the row. The phone toolbar's Tool family pickers use the same popover.

The app gets one central accent colour, Excalidraw's primary purple (`#6965db` light, `#a8a5ff` dark), used by every system control and changeable in one place when the app gets its own design.

On the desktop layout, the Properties panel's top lines up with the toolbar's top whenever the toolbar fits beside the panel. Otherwise it stays below the toolbar, as now.

## User Stories

1. As a phone user, I want each property concern behind its own trigger in the Action row, so that I only see the options I'm after.
2. As a phone user, I want a Stroke swatch in the Action row that shows the current stroke colour, so that I can see the colour without opening anything.
3. As a phone user, I want a Background swatch that shows the current background colour (a checkerboard when transparent), so that I can see the fill at a glance.
4. As a phone user, I want the Background swatch only when a background applies to the Tool or Selection, so that the row has nothing I can't use.
5. As a phone user, I want a Properties (sliders) trigger that opens fill, stroke width, stroke style, sloppiness, edges and opacity, so that the style options are together and fit without scrolling in portrait.
6. As a phone user, I want the Properties popover to show only the groups that apply (e.g. only opacity for text), so that it stays small.
7. As a phone user, I want a `Tт` trigger for font size and text alignment when text properties apply, so that text styling is one tap away.
8. As a phone user, I want an Actions (`…`) trigger with Layers and Actions while something is selected, so that z-order, Duplicate and Delete are within reach.
9. As a phone user with nothing selected and the hand, selection or eraser Tool armed, I want the Action row to be empty, so that nothing irrelevant is shown.
10. As a phone user with a shape Tool armed and nothing selected, I want the style triggers to set the style of the next Element, so that I can choose a style before drawing.
11. As a phone user with a mixed Selection (e.g. a rectangle and a text), I want every trigger that applies to any of its Elements, so that I can style all of them.
12. As a phone user, I want a popover to stay open while I tap its options, so that I can try several values and watch the Canvas.
13. As a phone user, I want the trigger of the open popover highlighted, so that I know which popover I'm in.
14. As a phone user, I want one tap on another trigger to switch to its popover, so that moving between colour and style is quick.
15. As a phone user, I want a tap on the open popover's own trigger to close it, so that the toggle feels natural.
16. As a phone user, I want a touch on the Canvas while a popover is open to only close the popover, so that a mistimed tap never clears my Selection.
17. As a phone user, I want a drag or pinch on the Canvas while a popover is open to also only close it, so that the Canvas never moves or changes unexpectedly.
18. As a phone user, I want the popover to look like excalidraw.com's (island, radius 8, padding 12, shadow, pointer tip toward its trigger), so that the app feels like Excalidraw.
19. As a phone user, I want the popover as wide as its content, so that its spacing is even and compact.
20. As a phone user, I want the popover centred above its trigger but at least 8 pt from the screen edges, so that it's never cut off.
21. As a phone user, I want the popover's bottom edge 12 pt above the Action row, so that it doesn't cover the triggers.
22. As a phone user, I want the popover to fade in and out, so that it doesn't jump.
23. As a phone user in landscape, I want a popover taller than the space above the Action row to be capped to that space and scroll, so that all its content stays reachable.
24. As a phone user, I want the Stroke and Background popovers to show a title, the 5×3 palette grid, the shades of the current colour and the hex code field straight away, so that every colour is one tap away.
25. As a phone user, I want "No shades available for this color" when the current colour has no shades, so that I understand why there are none.
26. As a phone user typing a hex code, I want the Action row, toolbar and open popover to move up above the keyboard, so that I can see the field I'm typing in.
27. As a phone user, I want the bar and popover to move back down when the keyboard closes, so that the layout returns to normal.
28. As a phone user, I want a popover to close by itself when its trigger disappears (e.g. undo removes the Selection while `…` is open), so that it never shows options for nothing.
29. As a phone user, I want an open popover to update its values when the Selection's properties change underneath it (e.g. undo), so that it always shows the truth.
30. As a phone user, I want Duplicate and Delete inside `…` on a narrow row (portrait), so that the row isn't crowded.
31. As a phone user, I want Delete directly on the Action row once the row is at least 374 pt wide, so that deleting is one tap in landscape.
32. As a phone user, I want Duplicate directly on the Action row once the row is at least 412 pt wide, so that duplicating is one tap in landscape.
33. As a phone user, I want the Rectangle/Diamond/Ellipse and Arrow/Line family pickers to use the same popover, so that every popover behaves the same.
34. As a VoiceOver user, I want an open popover to be modal, with focus moving into it, so that I don't wander onto the Canvas by accident.
35. As a VoiceOver user, I want the escape gesture to close the popover, so that I can leave it the standard way.
36. As a VoiceOver user, I want the triggers named (Stroke, Background, Properties, Text, Actions) and the swatches to read their colour name, so that I know what each one does.
37. As a phone user in Dark mode, I want the popovers and triggers in Excalidraw's dark chrome colours, so that they fit the dark Canvas.
38. As a user on any device, I want system controls (slider, toggles, menus, text cursor, the Gallery's add button, the active swatch ring) in Excalidraw's purple rather than the system blue, so that the app looks consistent.
39. As a user in Dark mode, I want the accent colour in Excalidraw's dark-theme primary, so that it's readable on dark surfaces.
40. As the app's designer, I want the accent colour defined in one place, so that I can change it when the app gets its own design.
41. As a desktop user (Mac, iPad), I want the Properties panel's top aligned with the toolbar's top when the toolbar fits beside it, so that the panel uses the space beside the toolbar.
42. As a desktop user in a narrow window (iPad Split View, small Mac window), I want the Properties panel to stay below the toolbar, so that the two never overlap.
43. As a desktop user resizing a window, I want the panel to switch between the two positions as the toolbar starts or stops fitting, so that the layout follows the window.
44. As a desktop user, I want the desktop Properties panel otherwise unchanged (its colour rows with top picks and the expanding picker), so that the layout I already like stays.

## Implementation Decisions

- **Scope.** Only the mobile layout (`DrawingLayout.mobile`) changes its Properties panel presentation. The desktop layout keeps its panel and only changes where its top sits. Excalidraw's in-between "compact" tablet layout is still not used: tablet sizes keep the desktop layout.
- **Action row model (new, pure value type, alongside `MobileToolSlot`).** Its inputs are the property groups the core reports (the existing `sections` of the panel state, unchanged), whether there is a Selection, and the row width. It produces the ordered Action row items:
  - Stroke if stroke colour applies.
  - Background if background colour applies.
  - Properties if any of fill, stroke width, stroke style, sloppiness, edges or opacity applies.
  - Text (`Tт`) if text properties apply.
  - Actions (`…`) if there is a Selection.
  - Delete on the row from 374 pt wide and Duplicate from 412 pt, both only with a Selection. They leave the `…` popover when they move onto the row.

  The model also holds which popover is open and handles these events:
  - tap a trigger: opens it if closed, switches to it if another is open, closes it if it's the open one.
  - Canvas touch: closes the open popover and reports that the touch is swallowed. It's a no-op when nothing is open.
  - items changed: closes the popover if its trigger is no longer among the items.

  The view only renders the model and forwards events to it.
- **Popover component (new, custom; ADR-0013).**
  - **Look and position:** an island with radius 8, padding 12 and Excalidraw's shadow, plus a pointer tip toward the anchor. It is as wide as its content, horizontally centred on its anchor and kept at least 8 pt from the container edges. Its bottom edge sits 12 pt above the Action row, or for a Tool family picker 12 pt above the toolbar.
  - **Height:** at most the space above the Action row minus 8 pt; the content scrolls beyond that.
  - **Behaviour:** it fades in and out. While it is open, a full-Canvas shield above the Canvas and below the chrome takes any touch and turns it into the model's Canvas-touch event. Action row triggers stay above the shield, so they keep working.
  - **Accessibility:** it is a modal accessibility container that moves focus into itself on open and closes on the escape gesture.
- **Popover geometry (pure functions on `DrawingLayout`).** Given the anchor's frame, the popover's content size, the container size and the Action row's top, they return the popover's origin, the pointer tip's x and the maximum height.
- **Tool family pickers** move from the system popover to the custom popover, anchored to their toolbar slot. Their open state follows the same rules: one open at a time, a Canvas touch closes it and is swallowed.
- **Popover contents** reuse the desktop panel's groups:
  - **Properties:** fill, stroke width, stroke style, sloppiness, edges, opacity.
  - **Text:** font size, text align.
  - **Actions:** Layers (four z-order buttons), then Duplicate and Delete unless they are on the row.
  - **Stroke / Background:** a title, then the full picker.

  The Properties panel's group views are split out so that the desktop panel and the phone popovers build from the same pieces. The single phone sheet and its Properties button are removed.
- **Colour picker.** The full picker (palette grid, shades, hex code field) is pulled out of the colour row view as its own view. The desktop colour row keeps its top picks and opens that picker inline. The phone colour popovers show it directly, without top picks. Swatch colours keep going through the Dark mode transform (ADR-0010).
- **Trigger look.**
  - **Swatch triggers:** 32×32, radius 5, 1 pt divider-coloured border. The Stroke swatch carries Excalidraw's hatch glyph; the Background swatch shows a checkerboard when transparent.
  - **Icon triggers (Properties, `Tт`, `…`, Delete, Duplicate):** 32×32, radius 8, with hit areas grown to 44 pt.
  - **Open trigger:** the checked fill.
  - **Spacing:** items sit 6 pt apart, left-aligned.
- **Keyboard.** The phone's bottom bar respects the keyboard's safe area, so it and the popover anchored to it move up together while the hex code field is being edited.
- **Accent colour.** A colour set named `AccentColor` in the app's asset catalog, registered as the global accent in the project spec. Light is `#6965db`, dark is `#a8a5ff`. Explicit uses of the accent (the Gallery's add button, the active swatch ring) keep referring to the accent rather than a literal. The chrome colour palette (`Chrome`) documents that the accent lives in the asset catalog, so that a redesign changes the asset and `Chrome`.
- **Desktop panel top.** A pure `DrawingLayout` function takes the container width and the toolbar's measured width. It returns the toolbar's top (the margin) when the centred toolbar leaves the panel's 195 pt plus a gap clear on the left. Otherwise it returns the current top below the toolbar. The view measures the toolbar's width and feeds it in.
- **Opacity slider** stays the system slider, now tinted by the accent colour.
- **Glossary.** The terms used are **Properties panel** (one concept, presented as a panel or as popovers) and **Action row**, as defined in `GLOSSARY.md`.

## Testing Decisions

- Tests check behaviour through public interfaces only: which items appear, what happens on each event, and where things are placed. They don't check SwiftUI view structure or private helpers. What each property does to an Element is already tested in the core and isn't retested.
- **Action row model** (Swift Testing, plain values; prior art: `MobileLayoutTests` for `MobileToolSlot`):
  - items per Tool and Selection, using the sections the core reports for rectangle, arrow, line, freedraw and text, plus a mixed Selection and an empty Action row;
  - the Delete and Duplicate thresholds at 365, 374, 412 and 450 pt;
  - open, switch and close on trigger taps;
  - a Canvas touch closes the popover and is reported as swallowed, and is not swallowed when nothing is open;
  - the popover closes when its trigger disappears and stays open when its trigger remains.
- **Getting real sections:** where useful, the model's inputs come from a real `CanvasController` and `Editor`, as in `PropertiesPanelTests`, so the tests rely on the core's real sections rather than hand-made ones.
- **`DrawingLayout` geometry** (prior art: `DrawingLayoutTests`):
  - popover origin centred on the anchor, clamped 8 pt from either edge;
  - tip x following the anchor when clamped;
  - maximum height in iPhone portrait and landscape;
  - desktop panel top for a MacBook Air window, iPad full screen, iPad Split View 678 and a 1024 pt Mac window.
- **One XCUITest flow on the iPhone simulator** (prior art: `GalleryFlowUITests`, launched with the sample Drawing):
  - select an Element, open Stroke, tap Properties: the Properties popover is open after one tap;
  - tap the Canvas: no popover, and the Element is still selected;
  - open a popover and use VoiceOver's escape action: it closes.
- **Checked by eye, not tested:** the accent colour and the popover's look, in light and Dark mode, on iPhone portrait and landscape, iPad and Mac, using `make screenshot`.

## Out of Scope

- Excalidraw's compact tablet layout (narrow side bar with popovers).
- The Arrow type, Edit arrow and Font picker triggers, and arrowheads: the app has no such features yet.
- The Link action in the Actions popover.
- A custom opacity slider in Excalidraw's style (light track, dark knob).
- On-screen Undo and Redo buttons in the Action row: undo and redo stay system gestures.
- Drag-to-pin top picks and the eyedropper.
- A redesign of the app's own colours beyond moving the accent to Excalidraw's purple.
- Any change to the desktop panel's contents or the desktop colour picker's behaviour.

## Further Notes

- `docs/layout-reference` §4.3–4.4 has excalidraw.com's measurements and reference screenshots (`iphone-portrait-properties-popover.png`, `-stroke-picker`, `-background-picker`, `-text-props-popover`, `-actions-popover`, `iphone-landscape-rect-selected.png`).
- ADR-0013 records why the popovers are custom and why they swallow Canvas touches; §4.4 already points to it.
- Suggested slicing into issues: (1) accent colour, (2) desktop panel top, (3) popover component and the Tool family pickers on it, (4) Action row model with the Properties and `Tт` popovers, (5) colour popovers with the shared picker and keyboard handling, (6) the `…` popover and the Delete/Duplicate thresholds. Slices 1 and 2 are independent; 4–6 depend on 3.

# Dark mode

Status: ready-for-agent
**ADRs:** ADR-0010, ADR-0003, ADR-0008, ADR-0007

## Problem Statement

The app is always light. ContentView forces the light appearance, so on a device in dark mode the app shows a bright white Canvas and light chrome. That is glaring at night and doesn't fit the rest of the system. On excalidraw.com, people can draw on a dark Canvas, and a Drawing looks the same there whatever theme others use. This app can't do that.

## Solution

The app follows the system appearance. In **Dark mode**, the Canvas, the chrome (toolbar, Properties panel, menus, sheets) and the Gallery, including its thumbnails, turn dark and match excalidraw.com's dark theme. On the Canvas, every Element colour and the Canvas background go through Excalidraw's dark-mode colour transform. Raster images stay unchanged. The selection and binding highlights use Excalidraw's dark-theme colours. Dark mode only changes what is shown. The Drawing's file and PNG exports always keep the Drawing's own colours. When the system appearance changes, the app switches immediately without losing the Selection, the Text view or the undo history.

## User Stories

1. As a user with my device in dark mode, I want the app to be dark too, so that it isn't glaring at night.
2. As a user, I want the app to follow the system appearance on its own, so that I don't have to set it anywhere in the app.
3. As a user whose device switches appearance automatically (e.g. at sunset), I want an open Drawing to switch right away, so that I don't have to reopen it.
4. As a user switching appearance mid-edit, I want my Selection, open Text view and undo history to stay as they are, so that nothing I'm doing is interrupted.
5. As a user, I want the Canvas background to be dark in Dark mode, so that the whole screen is dark rather than a white sheet inside dark chrome.
6. As a user, I want a Drawing with a custom `viewBackgroundColor` to show that background transformed the same way excalidraw.com does, so that it looks like it does there in dark mode.
7. As a user, I want black strokes to show as light strokes on the dark Canvas, so that I can still see them.
8. As a user, I want coloured strokes and fills to show as excalidraw.com shows them in its dark theme, so that a Drawing looks the same in both apps.
9. As a user, I want photos and other raster images to stay unchanged in Dark mode, so that they look right.
10. As a user, I want image placeholders (images not yet loaded or undecodable) to use Excalidraw's dark placeholder colours, so that they don't stand out as bright squares.
11. As a user, I want the selection frame, transform handles and Point handles to use Excalidraw's dark-theme selection colour, so that they stand out on the dark Canvas.
12. As a user, I want group frames to be visible on the dark Canvas, so that I can tell which group is selected.
13. As a user, I want the binding highlight to be visible on the dark Canvas, so that I can see where an arrow will bind.
14. As a user, I want the Box-select rectangle to be visible on the dark Canvas, so that I can see what I am enclosing.
15. As a user, I want Elements being erased to show faded on the dark Canvas, as they do in the light appearance, so that I can preview an Erase.
16. As a user editing text in Dark mode, I want the Text view to show the text in the colour it will have on the Canvas, so that the text doesn't change colour when I commit.
17. As a user, I want a committed text to keep its original (light-theme) colour in the file, so that it looks right on excalidraw.com and on light-mode devices.
18. As a user, I want the swatches of the colour picker and the Properties panel to show how each colour will look on the dark Canvas, so that picking "black" doesn't surprise me with a light stroke.
19. As a user, I want the colour values in the Properties panel (hex input, names for accessibility) to stay the Drawing's own colours, so that the file and what I type stay consistent.
20. As a user, I want a Selection with mixed colours to still show none chosen in Dark mode, as it does in the light appearance, so that the Properties panel behaves the same in both.
21. As a user, I want the chrome to use Excalidraw's dark-theme colours (islands, controls, checked states, glyphs), so that it looks consistent with the light version and with excalidraw.com.
22. As a user, I want disabled controls (e.g. undo/redo when nothing can be undone) to stay legible but dimmed in Dark mode, so that I can tell their state.
23. As a user, I want the Context menu and other system menus to appear in the system's dark style, so that they match the system.
24. As a Mac user, I want the Edit and Arrange menus and the window chrome to follow dark mode, so that the app fits in with other Mac apps.
25. As a Mac user, I want the custom cursors to stay visible on the dark Canvas, so that I don't lose the pointer.
26. As a user, I want the Gallery to be dark in Dark mode, so that browsing Drawings isn't glaring.
27. As a user, I want Gallery thumbnails to show Drawings as the dark Canvas would, so that they match what I see when I open them.
28. As a user, I want thumbnails to be correct right after the appearance changes, so that I don't see light thumbnails in a dark Gallery.
29. As a user, I want photos in thumbnails to stay unchanged in Dark mode, so that thumbnails match the opened Drawing.
30. As a user exporting a PNG in Dark mode, I want the export to use the Drawing's own (light) colours, so that whoever receives it sees the Drawing as made.
31. As a user, I want a Drawing made in Dark mode to open correctly on excalidraw.com and on light-mode devices, so that Dark mode never changes my files.
32. As a user, I want opening and saving a Drawing in Dark mode to leave its `viewBackgroundColor` and Element colours untouched, so that autosave doesn't change the file just because of the appearance.
33. As a user, I want the launch screen to use the dark Canvas colour in Dark mode, so that the app doesn't flash white when it opens.
34. As a user, I want the app icon to look the same in both appearances, so that I recognise it.
35. As a user of iPhone, iPad and Mac, I want Dark mode to behave the same on all three, so that I don't have to learn three versions.
36. As a user on iPad in Split View or Stage Manager, I want Dark mode to follow the system there too, so that windows look consistent.
37. As a user, I want drawing, panning and zooming to be as fast in Dark mode as in the light appearance, so that performance doesn't suffer.
38. As a VoiceOver user, I want colour names to stay those of the Drawing's colours (not the transformed ones), so that what I hear matches the file and excalidraw.com.
39. As a user, I want Excalidraw's "transparent" background colour to stay transparent in Dark mode, so that fills without a background stay unfilled.
40. As a user, I want outline arrowheads (which are filled with the Canvas colour) to match the dark Canvas, so that they don't show as white dots.

## Implementation Decisions

- **Dark mode is display-only (ADR-0010).** The file stores no theme, `viewBackgroundColor` and Element colours are never rewritten, and PNG export always uses the light colours.
- **The core owns the colour transform.** A pure function maps a colour (any CSS colour the core already parses) to its dark display colour exactly as Excalidraw's `applyDarkModeFilter` does: CSS `invert(93%)`, then `hue-rotate(180deg)`, with rounding and clamping per channel as in Excalidraw, and alpha kept. "transparent" stays transparent. It is exported through UniFFI so clients can show picker swatches.
- **The `Editor` has a dark-mode setting** (off by default) that the client sets from the system appearance and changes live. When it is on:
  - `geometry()` reports Element colours through the transform. The geometry cache already resets when the Canvas background changes and resets the same way when dark mode changes, so a switch regenerates once and then costs nothing per frame.
  - The Canvas colour used for outline arrowheads is the transformed background.
  - `overlay()` uses Excalidraw's dark-theme overlay colours. The selection colour is Excalidraw's dark `--color-selection`. The group frame and other colours Excalidraw themes with `getThemedColor` (e.g. group selection black, locked grey) go through the transform. The binding highlight and Box-select rectangle follow Excalidraw's dark rendering. Take the exact values from the excalidraw source.
  - `text_editor()` reports the transformed text colour.
  - A new query reports the Canvas background display colour, which is transformed when dark mode is on. The renderer clears to this colour instead of the hard-coded white.
  - `export()`, the Properties panel's reported values (Selection colours, mixed state) and the saved Scene are unaffected.
- **Rendering stays as it is (ADR-0008).** Clients render the colours the core reports. The Metal shaders don't change. Raster images are drawn as they are.
- **Client-owned Canvas colours** (image placeholder background and icon, Mac cursors) get dark variants that match Excalidraw's dark theme (e.g. placeholder `#2E2E2E` as in Excalidraw's dark image placeholder).
- **The chrome** drops the forced light appearance and gets dark variants of every hand-picked colour, taken from Excalidraw's dark theme (`theme.scss` dark block: island `#232329`, surfaces, selection/accent `#b4b0ff`, glyph colours). System-provided UI (Context menu, Mac menus, sheets' system parts) follows the system automatically.
- **Colour picker and Properties panel swatches** show the transformed colour in Dark mode, as Excalidraw does. Hex input, stored values and VoiceOver colour names stay the untransformed colours.
- **Thumbnails** are rendered by setting dark mode on the thumbnail's `Editor` and cached once per appearance: in memory and in the `DrawingStore`'s thumbnail cache, keyed by appearance as well as modification date. The Gallery shows the entry for the current appearance and renders it on first need.
- **The launch screen** background follows the appearance: white in light mode, Excalidraw's dark Canvas colour (the transform of `#ffffff`) in dark mode. The app icon is unchanged.
- **Live switching:** the client observes the system appearance and updates the `Editor`'s dark-mode setting, then redraws. No Scene reload. Selection, Text view and undo history are untouched.

## Testing Decisions

- Good tests check behaviour you can observe through public interfaces: the colours the `Editor` reports, the files written, the pictures the renderer produces. They don't check how those are computed.
- **Main seam: the core `Editor`**, written test-first as a new Rust integration test module (alongside `properties.rs`, `geometry_cache.rs`, `png_export.rs`, `text_editing.rs` in `crates/core/tests/integration/`):
  - The colour transform matches values computed with Excalidraw's `applyDarkModeFilter` for a table of colours: palette colours, black, white, `#1e1e1e`, colours with alpha, short hex, CSS names, "transparent".
  - With dark mode on, `geometry()` part colours, the outline arrowhead fill, `overlay()` colours and `text_editor()` colour are the dark display colours. With it off, they are unchanged.
  - The Canvas background query returns the transformed `viewBackgroundColor`, including for custom backgrounds.
  - Toggling dark mode regenerates geometry once and keeps the Selection, text editing and undo history.
  - `export()`, Properties panel values and the saved Scene JSON are identical with dark mode on and off.
- **Client tests (Swift)**, only where the client owns behaviour:
  - `ThumbnailsTests`: separate cached thumbnails per appearance, and a change of appearance doesn't serve the other appearance's thumbnail.
  - `CanvasRendererTests`: the frame is cleared to the background colour the core reports. Image placeholders use the dark variant in dark mode.
  - `PNGExportTests`: an export made while dark mode is on matches the light export.
  - `ColorPaletteTests` / `PropertiesPanelTests`: in dark mode, swatches display the transformed colour while the chosen value stays the original.
- **By eye:** `make screenshot DEVICE=mac|ipad|iphone` with the simulator or Mac in dark mode, compared with excalidraw.com's dark theme on the sample Drawing. Covers the chrome, Canvas, Gallery and launch screen.

## Out of Scope

- An in-app appearance setting (System / Light / Dark). The app only follows the system.
- Storing a theme in the `.excalidraw` file or rewriting colours.
- A dark option for PNG export.
- Inverting images. SVG images aren't supported, and raster images are never transformed.
- A dark app icon.
- Android and Linux clients. They get the core transform for free once they exist.

## Further Notes

- The v1 spec listed "dark mode / canvas theme" as out of scope, and v1 forced the light appearance because light chrome on dark materials clashed. This spec replaces that decision.
- The transform is affine in RGB, but the core applies it per colour (not per pixel). This matches Excalidraw exactly and keeps Metal out of it.
- Excalidraw reference: `packages/common/src/colors.ts` (`applyDarkModeFilter`, `getThemedColor`), `packages/excalidraw/css/theme.scss` (dark theme colours), `packages/element/src/renderElement.ts` (image placeholder, image handling), `packages/excalidraw/renderer/interactiveScene.ts` (overlay colours).

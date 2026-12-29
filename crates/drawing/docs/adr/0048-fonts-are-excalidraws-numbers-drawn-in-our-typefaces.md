# Fonts are Excalidraw's numbers, drawn in our typefaces

Builds on ADR-0003 and ADR-0008.

A text's Font is saved as the `fontFamily` excalidraw.com offers for the same look: Hand-drawn is 5 (Excalifont), Normal 6 (Nunito), Code 8 (Comic Shanns). Penta draws Normal in the sans font of its own UI (San Francisco on Apple, Inter on the web) and Code in Hack. So a Drawing keeps its look on excalidraw.com, though not its typefaces, and text in penta matches the rest of the app. The other families are drawn in the nearest Font and keep their number in the file: 2, 7, 9 and 10 as Normal, 3 as Code, 1 and unknown ones as Hand-drawn.

## Considered Options

- **Numbers of our own for Hack and the UI font**: excalidraw.com doesn't know them and would lay the text out with Excalifont's metrics.
- **Bundling Nunito and Comic Shanns**: Drawings would match excalidraw.com exactly, but neither font appears anywhere else in penta.
- **Inter on Apple too**: the same widths on every Device, but not the font of the UI there.
- **`system-ui` on the web Canvas**: a page can't read its outlines, so it would need a second, rasterising text renderer.

## Consequences

- Widths differ between Apple, the web and excalidraw.com, so a wrapped Label can break its lines differently in each. Baselines and line heights follow Excalidraw's metrics for the saved number.
- The web app ships Inter and uses it for its whole UI, so that the Canvas and the UI match.

# Fonts

Status: ready-for-agent
**ADRs:** ADR-0048, ADR-0003, ADR-0004, ADR-0006, ADR-0007, ADR-0008, ADR-0014, ADR-0028, Books ADR-0006

## Problem Statement

Code in my Notes, Tasks, Articles and EPUBs is shown in whatever monospaced font the platform picks, so it looks different on each Device. In a Drawing I can't write code or plain text at all: every text is hand-drawn, even in files from excalidraw.com whose author chose another font.

## Solution

Code is set in [Hack](https://github.com/source-foundry/hack) everywhere in the app, at a size that matches the text around it. In EPUBs, Hack only stands in where the book names no font of its own.

Texts in a Drawing get a **Font**: Hand-drawn (the default), Normal (the sans font of the app's UI) or Code (Hack). It is picked in the Properties panel, as on excalidraw.com. The web app uses one bundled sans font, Inter, for its UI and its Canvas.

## User Stories

### Code in text

1. As a user, I want inline code and fenced code blocks in Notes set in Hack, so that code is easy to read and looks the same on every Device.
2. As a user, I want the same in Task Descriptions.
3. As a user, I want the same in Articles.
4. As a user, I want code in the Titles and previews of Tasks and Notes set in Hack, so that lists match what I open.
5. As a user, I want code in the Quick Add field set in Hack.
6. As a user, I want code's lowercase letters as tall as those of the text around it, so that a line reads evenly.
7. As a user, I want code to follow the system's text size as the text around it does.
8. As a user, I want code within bold text or a heading to look bold, so that emphasis isn't lost.
9. As a user, I want code within italic text to look slanted.
10. As a user, I want characters Hack lacks to come from the system's fonts, so that nothing is missing.
11. As a user, I want page numbers, percentages and other counters to stay in the UI font.

### EPUBs

12. As a reader, I want code in a book that names no font for it set in Hack.
13. As a reader, I want text the book sets in just `monospace` in Hack, as that names no font either.
14. As a reader, I want every font a book names, monospaced or not, kept as the author intended.
15. As a reader, I want the book's sizes, weights and colors kept.
16. As a reader, I want my Reading Progress, Highlights and Comments to stay at their words.
17. As a reader, I want PDFs unchanged.

### Font in Drawings

18. As a user, I want to pick Hand-drawn, Normal or Code for the next text, so that I can write labels, prose and code.
19. As a user, I want new texts Hand-drawn until I pick another Font, so that nothing changes for me by default.
20. As a user, I want the Font I picked to stay for the texts after it, as the font size does.
21. As a user, I want to change the Font of the selected texts.
22. As a user, I want to change the Font of a shape's or arrow's Label by selecting the shape or arrow.
23. As a user, I want to change the Font while I edit a text, and see it at once.
24. As a user, I want the text's box to fit after a Font change, and a Label to wrap again and grow its shape if needed.
25. As a user, I want a Font change to be one undo step.
26. As a user, I want the panel to show the Font of the Selection, or none chosen where it is mixed.
27. As a phone user, I want the Font in the `Tт` popover, with the font size and alignment.
28. As a VoiceOver user, I want the Font buttons to say their names.
29. As a user, I want the Text view to show the Font being edited, with letters where the Canvas will draw them, so that nothing jumps when I commit.
30. As a user, I want Normal and Code sharp at every zoom.
31. As a user, I want thumbnails, Exports and other Image Files to show the Fonts.
32. As a user, I want Normal and Code texts to stay sans and code on excalidraw.com.
33. As a user, I want texts from excalidraw.com in another font shown in the nearest Font, without the file changing.
34. As a user, I want the texts I already made in penta to look as they do now.

### Web app

35. As a web user, I want the UI and Normal text on the Canvas in the same font.
36. As a web user, I want the fonts to work offline.
37. As a web user, I want scripts the bundled font lacks to show in the system's font in the UI.

## Implementation Decisions

### Font files

- Hack Regular 3.003 is bundled unchanged for Apple and the web (309 KB, 148 KB gzipped), with its licence. No other styles: bold and italic are synthesised, by the browser on the web and with text attributes on Apple.
- Inter is bundled for the web only, with its licence: a variable font with the weight axis, the optical size fixed at 14, and Regular as the default instance. It is cut down to Latin, punctuation, arrows and maths (about 253 KB, 128 KB gzipped). The kerning stays.
- The document on Excalifont becomes one on all bundled fonts, with how each file is made. The web build, the Docker image and the precache take in the new files.

### Code in text

- On Apple, one function gives the code font for a text font: Hack at the size that matches its x-height, with bold and italic synthesised, scaling with Dynamic Type. The Markdown styler and the Title formatting both use it. Hack is registered with the process once.
- The scale comes from the two fonts' x-heights, not from a constant: about 95 % next to San Francisco. Hack and Inter are equal (0.547 and 0.546), so the web's 90 % rule goes.
- The web's two code rules become one.

### EPUBs

- The Reader adds a Hack font face to each chapter, served by the book's scheme handler under a path no file of a book can have.
- `pre`, `code`, `kbd`, `samp` and `tt` get Hack with zero specificity and ahead of the book's styles, so that any font the book sets for them wins.
- In the book's own styles, including inline ones, the generic `monospace` becomes Hack, falling back to `monospace`. Fonts named before it still win.
- Text keeps the size it would have without Hack. WebKit makes text in just `monospace` smaller by default; this must not change.
- The DOM's text is untouched, so the core's positions hold.

### Font in the core

- A `Font` of Hand-drawn, Normal and Code. The core alone maps it from and to `fontFamily` (ADR-0048): 5, 6 and 8 are written; when read, 2, 6, 7, 9 and 10 are Normal, 3 and 8 Code, all others Hand-drawn.
- `Font` is a new `Property`, part of the style of the next Element and of the properties shown. It applies wherever font size does.
- Setting it writes `fontFamily` and Excalidraw's `lineHeight` for that family, then refits the text as a font size change does. A text that already has that Font is left alone, so a Cascadia text isn't rewritten by picking Code.
- The `TextMeasurer` port takes the Font as well as the size. Text lines in the geometry and the Text view's description carry the Font instead of the family number, so clients never see Excalidraw's numbers.
- Baselines keep using Excalidraw's metrics for the saved family.

### Font in the clients

- The Excalifont class of each client becomes a class for any of the three typefaces, holding its own glyph cache. One object picks the typeface by Font and is the measurer.
- San Francisco changes its shapes and spacing with size. The Canvas lays it out at one fixed optical size and tracking, that of body text, and scales it, so that widths grow linearly. The Text view must use the same.
- On the web, the Text view turns off font features the outline reader doesn't apply (contextual alternates and ligatures), so that the widths agree.
- Characters a font lacks behave as with Excalifont today: the system's fonts on Apple, a placeholder box on the web Canvas.
- The Properties panel gets a "Font" row of three buttons above "Font size", on both clients and in the phone's `Tт` popover. Names and icons follow excalidraw.com: Hand-drawn, Normal, Code.
- Font sizes aren't adjusted per Font: M is 20 in each, as on excalidraw.com. Normal and Code therefore look larger than Hand-drawn.
- The web UI uses Inter with `system-ui` as the fallback, also in text drawn outside the core.

## Testing Decisions

Tests check what a user or a file sees, never which class did it. No new seams:

- **The core's Editor**, with the fixed-width measurer double, now giving each Font its own width. Covers the mapping both ways, unknown families, the style of the next text, Selections and Labels, mixed Selections, a Font change while editing, refitting, one undo step, and that untouched texts keep their family. Prior art: the font size tests of text editing and Labels.
- **Typeface readers** on both clients, against numbers read from the real font files. Prior art: the Excalifont tests.
- **Text view and Canvas agreement**: same font, width and baseline for each Font, at several zooms. Prior art: the text editing tests and the Text view style tests.
- **The app's views in process** (`AppHarness`) and the web's property group tests: the Font row shows and sets the Font.
- **The Markdown styler and Title formatting tests**, and the web's browser tests: the font, the matched x-height, and bold and italic code.
- **The EPUB Reader view**, with test EPUBs for each case: no font, just `monospace`, a named font before `monospace`, an embedded font, an inline style, and an unchanged text size. Prior art: `theBooksOwnStylesAreKeptWithAFixedSideMargin`.
- **Reference pictures**: one with all three Fonts. The existing one with a text in another family changes on purpose.

No UI tests are needed.

## Out of Scope

- Excalidraw's font picker and its other fonts.
- Choosing the app's or an EPUB's fonts in Settings.
- Bold or italic text in Drawings.
- Syntax highlighting.
- Replacing fonts in PDFs.
- Fallback fonts for characters the web Canvas lacks.
- A Books reader on the web.

## Further Notes

- Penta always wrote `fontFamily` 5, so only Drawings with texts made elsewhere will look different.
- The app grows by about 309 KB, and the web app's first load by about 276 KB gzipped.
- Suggested order: Hack in text, then Font in the core, then the Canvas and panel on Apple, then Inter and the same on the web. EPUBs are independent of the rest once Hack is bundled.

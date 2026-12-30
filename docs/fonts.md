# Fonts

Bundled in `apple/penta/Resources/Fonts` (web: `web/fonts`, which also holds Hack), each with its licence next to it:

| Font | File | Licence | Used for |
|---|---|---|---|
| Excalifont | `Excalifont-Regular.ttf` | SIL OFL 1.1 (`OFL.txt`) | Hand-drawn texts in a Drawing; the `fontFamily` stays in the file |
| Inter 4.1 | `Inter.ttf` (web only) | SIL OFL 1.1 (`Inter-LICENSE.txt`) | The web app's UI, all weights, and Normal texts in a Drawing on the web; `system-ui` is the fallback (`web/src/fonts.css`) |
| Hack Regular 3.003 | `Hack-Regular.ttf` | MIT and Bitstream Vera (`Hack-LICENSE.md`) | Code in Notes, Descriptions, Articles, Titles, previews and Quick Add, and Code texts in a Drawing |

## Hack

From the `Hack-v3.003-ttf.zip` release of
<https://github.com/source-foundry/Hack> (`ttf/Hack-Regular.ttf`; the licence is its
`LICENSE.md`), without the hinting and glyph names, which neither Apple's platforms nor our
own outline reader use: every glyph, width and metric is the release's (164 kB instead of 309).

```sh
python3 -m venv /tmp/fvenv && /tmp/fvenv/bin/pip install fonttools
/tmp/fvenv/bin/pyftsubset <release>/ttf/Hack-Regular.ttf --output-file=Hack-Regular.ttf \
  --unicodes='*' --glyphs='*' --layout-features='*' --name-IDs='*' --notdef-outline \
  --no-hinting --no-glyph-names --drop-tables+=TTFA,DSIG
```

Only Regular is bundled: `CodeFont`
(`Tasks/CodeFont.swift`) registers it with the process, sizes it to the x-height of the
text font around it (about 95 % next to San Francisco) and synthesises bold and
italic: with stroke and obliqueness in attributed strings, and with its `Renderer` in
SwiftUI `Text` (`TitleText`), which draws neither.

On the web the same file is `web/fonts/Hack-Regular.ttf`, declared with the
`--font-code` stack (`ui-monospace, monospace` as fallback) in `web/src/fonts.css`.
Inline and fenced code have the size of their text, as Hack and Inter share an
x-height; the browser synthesises bold and italic. The build hashes and precaches it.

## Inter

A variable font with the weight axis (100 to 900), the optical size fixed at 14
and Regular as the default instance, cut down to Latin, punctuation, arrows and
maths with kerning kept (230 kB, 105 kB gzipped). Made from `InterVariable.ttf`
of <https://github.com/rsms/Inter/releases/tag/v4.1> (`Inter-4.1.zip`):

```sh
python3 -m venv /tmp/fvenv && /tmp/fvenv/bin/pip install fonttools brotli
/tmp/fvenv/bin/fonttools varLib.instancer InterVariable.ttf opsz=14 -o inter-opsz.ttf
/tmp/fvenv/bin/pyftsubset inter-opsz.ttf --output-file=Inter.ttf --no-hinting \
  --unicodes="U+0020-007E,U+00A0-017F,U+0218-021B,U+02C6,U+02DA,U+02DC,U+2000-206F,U+20AC,U+2190-21FF,U+2200-22FF,U+2100-214F,U+25A0-25FF" \
  --layout-features='*' --glyph-names --notdef-outline
```

`web/src/fonts.css` declares it and the `--font-ui` stack; the build hashes and
precaches it.

## Excalifont

### How the file is made

Excalidraw ships Excalifont as seven `woff2` files, each covering a range of
Unicode (`packages/excalidraw/fonts/Excalifont`). CoreText cannot read `woff2`
and would have to know which file to ask for, so they are merged into one
TrueType file with fontTools (162 kB):

```sh
python3 -m venv /tmp/fvenv && /tmp/fvenv/bin/pip install fonttools brotli
cd <excalidraw checkout>/packages/excalidraw/fonts/Excalifont
for f in *.woff2; do /tmp/fvenv/bin/python -c "
from fontTools.ttLib import TTFont; f = TTFont('$f'); f.flavor = None; f.save('/tmp/${f%.woff2}.ttf')"; done
/tmp/fvenv/bin/python -c "
from fontTools.merge import Merger; import glob
Merger().merge(sorted(glob.glob('/tmp/Excalifont-Regular-*.ttf'))).save('Excalifont-Regular.ttf')"
```

The metrics the core uses for the baseline (`unitsPerEm` 1000, ascender 886,
descender -374) are Excalidraw's own `FONT_METADATA` for Excalifont and match
the file's `hhea` table.

### Where it is used

- `Typeface` (`Drawings/Rendering/Typeface.swift`) is one typeface, Excalifont, Hack
  or San Francisco, with its own glyph cache; it turns lines of text into glyph
  outlines (ADR-0008). `Typefaces` picks one by `Font` and is the core's
  `TextMeasurer`, measuring with CoreText.
- San Francisco changes shape and spacing with size, so it is laid out at one
  size, with the optical size and tracking of 17 pt body text, and scaled: widths
  grow linearly. `Typeface.textAttributes(size:)` sets a text view the same way
  (font plus the `kern` the platform's own tracking lacks), so the Text view and the
  Canvas agree at every zoom.
- `Editor.withTypefaces()` creates an editor that measures with them.
- Text is drawn as filled paths through the stencil fill, so it is sharp at
  every zoom; characters the font lacks come from the system's fallback fonts.

### On the web

- `Typeface` (`web/src/drawings/text/Typeface.ts`) is the same on the web: one
  typeface with its own glyph cache, read by `TrueTypeFont` (`cmap`, `hmtx`, `GPOS`
  `kern` and `glyf`; for the variable Inter its default instance, Regular).
  `Typefaces` picks one by `Font` and is the core's `TextMeasurer`. A character a
  typeface lacks shows its `.notdef`, or a box where that is blank (Excalifont).
- `loadTypefaces` fetches the three files by the URLs `fonts.css` gives Inter and
  Hack, so the browser (offline: the precache) serves the UI and the Canvas from one
  download; Excalifont's bytes also make the "Excalifont" CSS family.
- The Text view sets kerning on and ligatures off (`textViewStyle`): the outline
  reader applies pair kerning only, no `calt` or `liga`.

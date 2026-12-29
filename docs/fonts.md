# Fonts

Bundled in `apple/penta/Resources/Fonts` (web: `web/fonts`, which also holds Hack), each with its licence next to it:

| Font | File | Licence | Used for |
|---|---|---|---|
| Excalifont | `Excalifont-Regular.ttf` | SIL OFL 1.1 (`OFL.txt`) | Every text in a Drawing, whatever `fontFamily` the Element has; the family stays in the file |
| Inter 4.1 | `Inter.ttf` (web only) | SIL OFL 1.1 (`Inter-LICENSE.txt`) | The web app's UI, all weights; `system-ui` is the fallback (`web/src/fonts.css`) |
| Hack Regular 3.003 | `Hack-Regular.ttf` | MIT and Bitstream Vera (`Hack-LICENSE.md`) | Code in Notes, Descriptions, Articles, Titles, previews and Quick Add |

## Hack

Unchanged from the `Hack-v3.003-ttf.zip` release of
<https://github.com/source-foundry/Hack> (`ttf/Hack-Regular.ttf`; the licence is its
`LICENSE.md`). Only Regular is bundled: `CodeFont`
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

- `Excalifont` (`Drawings/Rendering/Excalifont.swift`) implements the core's
  `TextMeasurer` with CoreText and turns lines of text into glyph outlines,
  cached per glyph (ADR-0008).
- `Editor.withExcalifont()` creates an editor that measures with it.
- Text is drawn as filled paths through the stencil fill, so it is sharp at
  every zoom; characters the font lacks come from the system's fallback fonts.

import type { Font } from "../../../generated/penta_web.js";
import { GeometryVerb } from "../rendering/GeometryBuffers";
import { type GlyphOutline, TrueTypeFont } from "./TrueTypeFont";

export type { GlyphOutline };

/** Measures text for the core; see the core's `TextMeasurer`. */
export interface TextMeasurer {
  /** The advance width in Scene units of `text`, a single line, set in `font` at `fontSize`. */
  lineWidth(text: string, font: Font, fontSize: number): number;
}

/** A line of text set in a typeface at the design size: each glyph's outline and position, and the line's advance width. */
export interface LineLayout {
  glyphs: {
    outline: GlyphOutline;
    /** Where the glyph's origin is on the baseline. */ x: number;
  }[];
  width: number;
}

/**
 * One typeface (Excalifont, Inter or Hack) with its own glyph cache, a port of
 * the Swift `Typeface`. It measures text and hands the renderer glyph
 * outlines, cached per glyph, so that text is drawn as filled paths that stay
 * sharp at any zoom (ADR-0008).
 *
 * Lines are laid out once at the design size and scaled: widths grow linearly
 * with the font size. A character the typeface lacks shows as a box, its
 * `.notdef` if that has an outline.
 */
export class Typeface {
  /**
   * The design size: units per em, and the size every line is set at so that
   * advances and outlines are in design units.
   */
  static readonly designSize = 1000;

  private readonly font: TrueTypeFont;
  /** Design units per font unit. */
  private readonly scale: number;
  private readonly glyphs = new Map<number, GlyphOutline>();

  /** Throws if `bytes` is not a font this app can read. */
  constructor(bytes: Uint8Array) {
    this.font = new TrueTypeFont(bytes);
    this.scale = Typeface.designSize / this.font.unitsPerEm;
  }

  /** Number of distinct glyph outlines made so far; a glyph is made once, however often and wherever it is drawn. */
  get cachedGlyphCount(): number {
    return this.glyphs.size;
  }

  /** The advance width of `text`, a single line, at `fontSize`, in the units of that size. */
  lineWidth(text: string, fontSize: number): number {
    return (this.advances(text).width * fontSize) / Typeface.designSize;
  }

  /** `text`, a single line, laid out at the design size. */
  layout(text: string): LineLayout {
    const { positions, width } = this.advances(text);
    const glyphs = positions.flatMap(({ glyph, x }) => {
      const outline = this.outline(glyph);
      return outline.verbs.length > 0 ? [{ outline, x }] : [];
    });
    return { glyphs, width };
  }

  /** The glyph of every character of `text` with its pen position, and the total advance, in design units. */
  private advances(text: string): { positions: { glyph: number; x: number }[]; width: number } {
    const positions: { glyph: number; x: number }[] = [];
    let x = 0;
    let previous: number | undefined;
    for (const character of text) {
      const glyph = this.font.glyphIndex(character.codePointAt(0)!);
      if (previous !== undefined) x += this.font.kerning(previous, glyph) * this.scale;
      positions.push({ glyph, x });
      x += this.font.advance(glyph) * this.scale;
      previous = glyph;
    }
    return { positions, width: x };
  }

  private outline(glyph: number): GlyphOutline {
    let outline = this.glyphs.get(glyph);
    if (!outline) {
      let raw = this.font.outline(glyph);
      if (glyph === missingGlyph && raw.verbs.length === 0) raw = this.missingGlyphBox();
      outline = { verbs: raw.verbs, coords: raw.coords.map((value) => value * this.scale) };
      this.glyphs.set(glyph, outline);
    }
    return outline;
  }

  /**
   * A hollow box in font units, 0.7 em tall and inset in the missing
   * glyph's advance, for a typeface whose own missing glyph is blank (Excalifont's). The inner
   * rectangle runs the other way round, so the nonzero rule leaves it empty.
   */
  private missingGlyphBox(): GlyphOutline {
    const em = this.font.unitsPerEm;
    const advance = this.font.advance(missingGlyph);
    const [left, right, top, bottom] = [0.1 * advance, 0.9 * advance, -0.7 * em, 0];
    const inset = 0.06 * em;
    const { move, line } = GeometryVerb;
    return {
      verbs: [move, line, line, line, move, line, line, line],
      // y points down: the box stands on the baseline.
      // The outer rectangle, then the inner one.
      coords: [
        [left, top, right, top, right, bottom, left, bottom],
        [left + inset, top + inset, left + inset, bottom - inset],
        [right - inset, bottom - inset, right - inset, top + inset],
      ].flat(),
    };
  }
}

/** The glyph a font maps every character it lacks to (`.notdef`). */
const missingGlyph = 0;

/** The files of the three typefaces, in the order of `Font`. */
export interface TypefaceFiles {
  handDrawn: Uint8Array;
  normal: Uint8Array;
  code: Uint8Array;
}

/**
 * The three typefaces, one per `Font`: Excalifont, Inter and Hack. The object
 * the core measures with; it picks the typeface by Font. A port of the Swift
 * `Typefaces`.
 */
export class Typefaces implements TextMeasurer {
  readonly handDrawn: Typeface;
  readonly normal: Typeface;
  readonly code: Typeface;

  /** Throws if a file is not a font this app can read. */
  constructor(files: TypefaceFiles) {
    this.handDrawn = new Typeface(files.handDrawn);
    this.normal = new Typeface(files.normal);
    this.code = new Typeface(files.code);
  }

  /** The typeface of `font`: a `Font`'s number, which `GeometryFont` shares. */
  typeface(font: number): Typeface {
    return [this.handDrawn, this.normal, this.code][font] ?? this.handDrawn;
  }

  lineWidth(text: string, font: Font, fontSize: number): number {
    return this.typeface(font).lineWidth(text, fontSize);
  }
}

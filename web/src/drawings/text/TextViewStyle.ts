import { Font, TextAlign, type TextEditor } from "../../core/Core";

/** Room on each side of the text, in points, for the caret at the end of a line. */
export const caretRoom = 6;

/** The CSS family of Hand-drawn texts; see `loadTypefaces`. Inter and Hack are declared by `fonts.css`. */
export const handDrawnFamily = "Excalifont";

const families: Record<Font, string> = {
  [Font.HandDrawn]: handDrawnFamily,
  [Font.Normal]: "Inter, system-ui, sans-serif",
  [Font.Code]: "Hack, ui-monospace, monospace",
};

/** The CSS properties that put the Text view where, and make it look as, the core says. */
export interface TextViewStyle {
  left: string;
  top: string;
  width: string;
  height: string;
  fontFamily: string;
  fontKerning: string;
  fontVariantLigatures: string;
  fontSize: string;
  lineHeight: string;
  textAlign: string;
  color: string;
  transform: string;
  whiteSpace: string;
}

const alignments: Record<TextAlign, string> = {
  [TextAlign.Left]: "left",
  [TextAlign.Center]: "center",
  [TextAlign.Right]: "right",
};

/**
 * The view is the box of the text, so the text sits where the core draws it
 * once the editing is over: the same typeface at the font size times the
 * zoom, lines of the same height, no padding but a little room beside the
 * text (a port of the Swift `TextEditorOverlay`'s placing).
 *
 * The outline reader applies pair kerning and nothing else, so the view does
 * the same: no ligatures or contextual alternates (Inter's `calt`, Hack's
 * `calt` and `liga`), or the widths would differ from the Canvas's.
 */
export function textViewStyle(editor: TextEditor): TextViewStyle {
  const red = (editor.color >>> 24) & 0xff;
  const green = (editor.color >>> 16) & 0xff;
  const blue = (editor.color >>> 8) & 0xff;
  const alpha = ((editor.color & 0xff) / 255) * editor.opacity;
  return {
    left: `${editor.x - caretRoom}px`,
    top: `${editor.y}px`,
    width: `${editor.width + 2 * caretRoom}px`,
    height: `${editor.height}px`,
    fontFamily: families[editor.font],
    fontKerning: "normal",
    fontVariantLigatures: "none",
    fontSize: `${editor.fontSize}px`,
    lineHeight: `${editor.fontSize * editor.lineHeight}px`,
    textAlign: alignments[editor.align],
    color: `rgba(${red}, ${green}, ${blue}, ${alpha})`,
    // The core turns clockwise on the screen, as CSS does.
    transform: `rotate(${editor.angle}rad)`,
    whiteSpace: editor.fixedWidth ? "pre-wrap" : "pre",
  };
}

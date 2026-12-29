import { describe, expect, it } from "vitest";
import "../../fonts.css";
import { Font, TextAlign, type TextEditor } from "../../core/Core";
import { loadTypefaces } from "./LoadTypefaces";
import { textViewStyle } from "./TextViewStyle";

const editor = (font: Font, fontSize: number): TextEditor => ({
  text: "",
  x: 0,
  y: 0,
  width: 0,
  height: 0,
  fontSize,
  lineHeight: 1.25,
  font,
  align: TextAlign.Left,
  color: 0xff,
  opacity: 1,
  angle: 0,
  zoom: 1,
  fixedWidth: false,
});

/**
 * The Text view must be as wide as the Canvas draws the text, in every Font,
 * so that nothing jumps on commit. Pairs that kern, and ones a font would turn
 * into a ligature or a contextual alternate, make the widths differ if the
 * view's features don't match what the outline reader applies.
 */
describe("the Text view", () => {
  it("is as wide as the Canvas's text in every Font, at several zooms", async () => {
    const typefaces = await loadTypefaces();
    const text = "AVAT To fi ffl -> => != www <= Hello, World";
    const view = document.createElement("span");
    document.body.append(view);

    for (const font of [Font.HandDrawn, Font.Normal, Font.Code]) {
      for (const fontSize of [20, 20 * 1.7, 20 * 4]) {
        const { fontFamily, fontKerning, fontVariantLigatures, whiteSpace } = textViewStyle(
          editor(font, fontSize),
        );
        Object.assign(view.style, {
          fontFamily,
          fontKerning,
          fontVariantLigatures,
          whiteSpace,
          fontSize: `${fontSize}px`,
        });
        view.textContent = text;

        const expected = typefaces.lineWidth(text, font, fontSize);
        expect(view.getBoundingClientRect().width, `font ${font} at ${fontSize}`).toBeCloseTo(
          expected,
          0,
        );
      }
    }
    view.remove();
  });
});

import { darkModeColor, paletteColorName } from "../../core/Core";

/** The colour a swatch is drawn in: the colour itself, or in Dark mode the core's display colour, as on the dark Canvas. Only the drawing is affected; the chosen value and its spoken name stay `color`. */
export function displayColor(color: string, dark: boolean): string {
  return dark ? darkModeColor(color) : color;
}

/** What a screen reader reads for a colour: its name in the palette, else its hex code. */
export function colorName(color: string): string {
  const found = paletteColorName(color);
  if (!found) return `Colour ${color.toLowerCase()}`;
  return found.shade === undefined ? found.name : `${found.name}, shade ${found.shade}`;
}

/** Whether `color` draws nothing: `transparent`, anything that is no hex code, or a zero alpha. */
export function isTransparent(color: string): boolean {
  if (!color.startsWith("#")) return true;
  const digits = color.slice(1);
  if (digits.length === 4) return digits.endsWith("0");
  if (digits.length === 8) return digits.endsWith("00");
  return false;
}

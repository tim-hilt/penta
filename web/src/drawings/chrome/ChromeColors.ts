import { derive, penta, type Theme } from "../../settings/Theme";

/** One colour of the chrome in Light and in Dark mode. */
interface ChromeColor {
  /** The CSS custom property that holds it. */
  property: string;
  light: string;
  dark: string;
}

/**
 * The chrome's hand-picked colours, ported from the Swift `Chrome`. The
 * accent is forest green (`#2d6a4f` light / `#74c69d` dark); the checked
 * colours and the divider are tinted with it.
 */
const colors: readonly ChromeColor[] = [
  // Ink of the chrome's controls and text.
  { property: "--control-ink", light: "#1b1b1f", dark: "#e3e3e8" },
  { property: "--accent", light: "#2d6a4f", dark: "#74c69d" },
  // Text on the accent.
  { property: "--accent-ink", light: "#ffffff", dark: "#1b1b1f" },
  // Island and sheet surface: `--island-bg-color`.
  { property: "--island-fill", light: "#ffffff", dark: "#232329" },
  // Grey control group fill: `--color-surface-low`.
  { property: "--control-fill", light: "#ececf4", dark: "#232329" },
  // Checked tool fill and glyph: `--color-surface-primary-container`, `--color-on-primary-container`.
  { property: "--checked-fill", light: "#d8f3dc", dark: "#1b4332" },
  { property: "--checked-ink", light: "#081c15", dark: "#d8f3dc" },
  // Divider between tool groups.
  { property: "--divider", light: "#eef6f0", dark: "#46464f" },
  // Colour picker panel: `--color-surface-mid`.
  { property: "--picker-panel", light: "#f7f7f7", dark: "#18181b" },
  // Text field fill and border: `--input-bg-color`, `--input-border-color`.
  { property: "--input-fill", light: "#ffffff", dark: "#121212" },
  { property: "--input-border", light: "#ebebeb", dark: "#2e2e2e" },
  // Secondary text, markers and quotes.
  {
    property: "--secondary-ink",
    light: "color-mix(in srgb, #1b1b1f 65%, transparent)",
    dark: "color-mix(in srgb, #e3e3e8 65%, transparent)",
  },
  // Quiet fills: code fences, covers, pills and grey buttons.
  {
    property: "--subtle-fill",
    light: "color-mix(in srgb, #1b1b1f 10%, transparent)",
    dark: "color-mix(in srgb, #e3e3e8 10%, transparent)",
  },
  // Hovered menu rows.
  { property: "--hover-fill", light: "rgb(128 128 128 / 0.2)", dark: "rgb(128 128 128 / 0.2)" },
  // The page and its text: the browser's own, as before Themes.
  { property: "--page-fill", light: "canvas", dark: "canvas" },
  { property: "--page-ink", light: "canvastext", dark: "canvastext" },
];

/**
 * The chrome's colours as CSS custom properties, for Light or Dark mode: the
 * hand-picked ones for Penta, derived from the Theme's two colours otherwise.
 */
export function chromeColors(dark: boolean, theme: Theme = penta): Record<string, string> {
  if (theme === penta)
    return Object.fromEntries(colors.map((c) => [c.property, dark ? c.dark : c.light]));
  const variant = dark ? theme.dark : theme.light;
  const steps = derive(variant);
  return {
    "--control-ink": variant.text,
    "--accent": variant.text,
    "--accent-ink": variant.background,
    "--island-fill": steps.island,
    "--control-fill": steps.control,
    "--checked-fill": steps.checked,
    "--checked-ink": variant.text,
    "--divider": steps.divider,
    "--picker-panel": steps.control,
    "--input-fill": steps.page,
    "--input-border": steps.divider,
    "--secondary-ink": steps.secondary,
    "--subtle-fill": steps.control,
    "--hover-fill": steps.checked,
    "--page-fill": steps.page,
    "--page-ink": variant.text,
  };
}

/** Shows `element` (the page's root) and everything in it in the chrome's colours of `theme` in Light or Dark mode, form controls and scroll bars included. */
export function applyChromeColors(
  element: { style: { setProperty(name: string, value: string): void } },
  dark: boolean,
  theme: Theme = penta,
): void {
  for (const [property, value] of Object.entries(chromeColors(dark, theme))) {
    element.style.setProperty(property, value);
  }
  element.style.setProperty("color-scheme", dark ? "dark" : "light");
}

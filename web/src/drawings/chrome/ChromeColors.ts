import { accentShades } from "../../core/Core";
import { hex } from "../../settings/AccentColor";

/** One colour of the chrome in Light and in Dark mode. */
interface ChromeColor {
  /** The CSS custom property that holds it. */
  property: string;
  light: string;
  dark: string;
}

/**
 * The chrome's neutral colours, the same whatever the Accent Color, as the
 * Swift `Palette` has them.
 */
const colors: readonly ChromeColor[] = [
  // Ink of the chrome's controls and text.
  { property: "--control-ink", light: "#1b1b1f", dark: "#e3e3e8" },
  // Text on the accent.
  { property: "--accent-ink", light: "#ffffff", dark: "#1b1b1f" },
  // Island and sheet surface: `--island-bg-color`.
  { property: "--island-fill", light: "#ffffff", dark: "#232329" },
  // Grey control group fill: `--color-surface-low`.
  { property: "--control-fill", light: "#ececf4", dark: "#232329" },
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
];

/**
 * The chrome's colours as CSS custom properties, for Light or Dark mode:
 * the neutral ones, and the shades of `accent` (`#rrggbb`) that read well in
 * the mode (ADR-0047).
 */
export function chromeColors(dark: boolean, accent: string): Record<string, string> {
  const shades = accentShades(Number.parseInt(accent.slice(1), 16), dark);
  const chrome = {
    ...Object.fromEntries(colors.map((c) => [c.property, dark ? c.dark : c.light])),
    "--accent": hex(shades.accent),
    "--checked-fill": hex(shades.checkedFill),
    "--checked-ink": hex(shades.checkedInk),
    // Between tool groups.
    "--divider": hex(shades.divider),
  };
  shades.free();
  return chrome;
}

/** Shows `element` (the page's root) and everything in it in the chrome's colours with `accent` in Light or Dark mode, form controls and scroll bars included. */
export function applyChromeColors(
  element: { style: { setProperty(name: string, value: string): void } },
  dark: boolean,
  accent: string,
): void {
  for (const [property, value] of Object.entries(chromeColors(dark, accent))) {
    element.style.setProperty(property, value);
  }
  element.style.setProperty("color-scheme", dark ? "dark" : "light");
}

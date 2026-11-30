/** A Theme's two colours in one mode, as `#rrggbb`. */
export interface Variant {
  background: string;
  text: string;
}

/** A Theme: a background and a text colour for Light and for Dark mode (ADR-0038). */
export interface Theme {
  id: string;
  name: string;
  light: Variant;
  dark: Variant;
}

/** The steps derived from a Variant by mixing its text into its background. */
export interface Steps {
  /** The page itself. */
  page: string;
  /** Islands and sheets. */
  island: string;
  /** Control fills. */
  control: string;
  /** Dividers and borders. */
  divider: string;
  /** Checked and selected fills. */
  checked: string;
  /** Secondary text and markers. */
  secondary: string;
}

/** How much text each step takes: the one definition, mirrored by the Swift `Theme` (ADR-0038). */
const percent = { island: 0.06, control: 0.1, divider: 0.16, checked: 0.2, secondary: 0.6 };

const channels = (hex: string): number[] =>
  [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16));

/** `background` with `amount` (0...1) of `text` mixed in, each channel rounded. */
export function mix(background: string, text: string, amount: number): string {
  const [b, t] = [channels(background), channels(text)];
  return `#${b
    .map((c, i) =>
      Math.round(c + (t[i]! - c) * amount)
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
}

/** The steps of a Variant. */
export function derive({ background, text }: Variant): Steps {
  return {
    page: background,
    island: mix(background, text, percent.island),
    control: mix(background, text, percent.control),
    divider: mix(background, text, percent.divider),
    checked: mix(background, text, percent.checked),
    secondary: mix(background, text, percent.secondary),
  };
}

/** The default Theme. Its chrome keeps Excalidraw's hand-picked colours (see `ChromeColors`); these are its page and text. */
export const excalidraw: Theme = {
  id: "excalidraw",
  name: "Excalidraw",
  light: { background: "#ffffff", text: "#1b1b1f" },
  dark: { background: "#121212", text: "#e3e3e8" },
};

const theme = (name: string, light: [string, string], dark: [string, string]): Theme => ({
  id: name.toLowerCase(),
  name,
  light: { background: light[0], text: light[1] },
  dark: { background: dark[0], text: dark[1] },
});

/** Excalidraw, then the provided Themes. */
export const providedThemes: readonly Theme[] = [
  excalidraw,
  theme("Butter", ["#fff8d6", "#3b3200"], ["#2b2610", "#f5ecc0"]),
  theme("Amber", ["#ffe9c2", "#3d2600"], ["#2e2110", "#fbdfae"]),
  theme("Mint", ["#dff5e8", "#0f3d28"], ["#10261c", "#c8ecd9"]),
  theme("Peach", ["#ffe3d6", "#4a1f10"], ["#2e1a14", "#fbd5c3"]),
  theme("Olive", ["#eceed3", "#2e3310"], ["#22250f", "#dfe3b8"]),
  theme("Forest", ["#d5e8d9", "#12301b"], ["#0f2216", "#c1dfc8"]),
  theme("Sky", ["#dcecfb", "#0f2f52"], ["#101d2c", "#c5def6"]),
  theme("Aubergine", ["#eadcf0", "#3a1646"], ["#231128", "#e4c9ee"]),
  theme("Gold", ["#f6e7b0", "#3d2e00"], ["#2a2208", "#f0de9c"]),
  theme("Lime", ["#e6f6c4", "#263d05"], ["#1a2508", "#d9efab"]),
  theme("Orchid", ["#f6dcef", "#4a1240"], ["#2a1226", "#f3cbe9"]),
];

/** The Theme with `id`; Excalidraw when there is none (unknown, deleted or never chosen). */
export function themeNamed(id: string | null): Theme {
  return providedThemes.find((t) => t.id === id) ?? excalidraw;
}

/** The destructive red of the chrome in Light and Dark mode, which no Theme changes. */
const destructive = { light: "#c92a2a", dark: "#e03131" };

const luminance = (hex: string): number => {
  const [r, g, b] = channels(hex).map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
};

/** The WCAG contrast ratio of two colours, 1...21. */
export function contrastRatio(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi! + 0.05) / (lo! + 0.05);
}

const minimumContrast = 4.5;

/**
 * Every pair of colours of `themes` that reads worse than 4.5:1, as a line
 * naming it: text on the page, text on islands and checked
 * fills, and the destructive red on the page. It only reports; colours are
 * never adjusted.
 */
export function contrastFailures(themes: readonly Theme[]): string[] {
  const failures: string[] = [];
  for (const { name, light, dark } of themes) {
    for (const [mode, variant] of [
      ["light", light],
      ["dark", dark],
    ] as const) {
      const steps = derive(variant);
      const pairs: [string, string, string][] = [
        ["text on page", variant.text, steps.page],
        ["text on island", variant.text, steps.island],
        ["text on checked", variant.text, steps.checked],
        ["destructive on page", destructive[mode], steps.page],
      ];
      for (const [what, foreground, background] of pairs) {
        const ratio = contrastRatio(foreground, background);
        if (ratio < minimumContrast)
          failures.push(`${name} ${mode}: ${what} ${ratio.toFixed(2)}:1`);
      }
    }
  }
  return failures;
}

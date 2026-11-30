import { afterEach, expect, it } from "vitest";
import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import { Appearance } from "./Appearance";
import { providedThemes } from "./Theme";
import { ThemeCards } from "./ThemeCards";
import { ThemeSetting } from "./ThemeSetting";

const memory = (): SettingsStorage => {
  const values = new Map<string, string>();
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
  };
};

const system = { matches: false, addEventListener() {}, removeEventListener() {} };

const setup = () => {
  const appearance = new Appearance(memory(), system);
  const themeSetting = new ThemeSetting(memory());
  const cards = new ThemeCards(appearance, themeSetting);
  document.body.append(cards.element);
  return { appearance, themeSetting, cards };
};

const radios = (cards: ThemeCards) =>
  Array.from(cards.element.querySelectorAll<HTMLInputElement>("input[type=radio]"));

afterEach(() => document.body.replaceChildren());

it("shows one card per Theme, Excalidraw first, with Excalidraw marked", () => {
  const { cards } = setup();
  const names = Array.from(cards.element.querySelectorAll("label"), (l) => l.textContent);
  expect(names).toEqual(providedThemes.map((t) => t.name));
  expect(names[0]).toBe("Excalidraw");
  expect(radios(cards).map((r) => r.checked)).toEqual(providedThemes.map((_, i) => i === 0));
});

it("applies a Theme when its card is chosen, and marks it", () => {
  const { cards, themeSetting } = setup();
  radios(cards)[3]!.click();
  expect(themeSetting.theme).toBe(providedThemes[3]);
  expect(radios(cards).map((r) => r.checked)).toEqual(providedThemes.map((_, i) => i === 3));
});

it("flips the cards to the variant in effect when Appearance changes", () => {
  const { cards, appearance } = setup();
  const mint = providedThemes.findIndex((t) => t.name === "Mint");
  const label = () => cards.element.querySelectorAll("label")[mint]!;
  const rgb = (hex: string) => {
    const probe = document.createElement("i");
    probe.style.color = hex;
    return probe.style.color;
  };
  expect(label().style.background).toContain(rgb(providedThemes[mint]!.light.background));
  appearance.choice = "dark";
  expect(label().style.background).toContain(rgb(providedThemes[mint]!.dark.background));
  expect(label().style.color).toBe(rgb(providedThemes[mint]!.dark.text));
});

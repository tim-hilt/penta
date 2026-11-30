import { afterEach, expect, it } from "vitest";
import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import { Appearance } from "./Appearance";
import { providedThemes } from "./Theme";
import { ThemeCards } from "./ThemeCards";
import { ThemeSetting } from "./ThemeSetting";
import { ThemeStore } from "./ThemeStore";
import { MemoryStorage } from "../storage/MemoryStorage";

const memory = (): SettingsStorage => {
  const values = new Map<string, string>();
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
  };
};

const system = {
  matches: false,
  addEventListener() {},
  removeEventListener() {},
};

const setup = async () => {
  const appearance = new Appearance(memory(), system);
  const themeSetting = new ThemeSetting(memory(), await ThemeStore.open(new MemoryStorage()));
  const cards = new ThemeCards(appearance, themeSetting);
  document.body.append(cards.element);
  return { appearance, themeSetting, cards };
};

const radios = (cards: ThemeCards) =>
  Array.from(cards.element.querySelectorAll<HTMLInputElement>("input[type=radio]"));

afterEach(() => document.body.replaceChildren());

it("shows one card per Theme, Excalidraw first, with Excalidraw marked", async () => {
  const { cards } = await setup();
  const names = Array.from(cards.element.querySelectorAll("label"), (l) => l.textContent);
  expect(names).toEqual(providedThemes.map((t) => t.name));
  expect(names[0]).toBe("Excalidraw");
  expect(radios(cards).map((r) => r.checked)).toEqual(providedThemes.map((_, i) => i === 0));
});

it("applies a Theme when its card is chosen, and marks it", async () => {
  const { cards, themeSetting } = await setup();
  radios(cards)[3]!.click();
  expect(themeSetting.theme).toBe(providedThemes[3]);
  expect(radios(cards).map((r) => r.checked)).toEqual(providedThemes.map((_, i) => i === 3));
});

it("flips the cards to the variant in effect when Appearance changes", async () => {
  const { cards, appearance } = await setup();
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

const click = (name: string, scope: ParentNode = document) =>
  Array.from(scope.querySelectorAll("button"))
    .find((b) => b.textContent === name || b.getAttribute("aria-label") === name)!
    .click();

const type = (input: HTMLInputElement, value: string) => {
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
};

const names = (cards: ThemeCards) =>
  Array.from(cards.element.querySelectorAll(".theme-card"), (l) => l.textContent);

const create = (cards: ThemeCards, name: string, color?: string) => {
  click("New Theme");
  type(cards.element.querySelector<HTMLInputElement>(".theme-name")!, name);
  if (color) type(cards.element.querySelector<HTMLInputElement>("input[type=color]")!, color);
};

it("creates a Custom Theme as a copy of the selected one and applies it on Done", async () => {
  const { cards, themeSetting } = await setup();
  radios(cards)[3]!.click();
  click("New Theme");
  const field = cards.element.querySelector<HTMLInputElement>(".theme-name")!;
  expect(field.value).toBe("Mint copy");
  expect(cards.element.querySelectorAll(".theme-preview")).toHaveLength(2);
  expect(cards.element.querySelectorAll("input[type=color]")).toHaveLength(4);
  type(field, "  Mine ");
  click("Done", cards.element);
  expect(themeSetting.theme.name).toBe("Mine");
  expect(names(cards).at(-2)).toBe("Mine");
  expect(radios(cards).at(-1)!.checked).toBe(true);
});

it("applies edits live and Cancel reverts them", async () => {
  const { cards, themeSetting } = await setup();
  create(cards, "Temp", "#123456");
  expect(themeSetting.theme.light.background).toBe("#123456");
  click("Cancel", cards.element);
  expect(themeSetting.theme.name).toBe("Excalidraw");
  expect(names(cards)).toEqual([...providedThemes.map((t) => t.name), "+"]);
});

it("edits a Custom Theme, duplicates and deletes it; deleting the applied one falls back", async () => {
  const { cards, themeSetting } = await setup();
  create(cards, "Mine");
  click("Done", cards.element);
  const item = () => cards.element.querySelectorAll(".theme-item")[providedThemes.length]!;
  click("Edit", item());
  type(cards.element.querySelector<HTMLInputElement>(".theme-name")!, "Mine 2");
  click("Done", cards.element);
  expect(item().textContent).toContain("Mine 2");
  click("Duplicate", item());
  click("Done", cards.element);
  expect(names(cards).slice(-3)).toEqual(["Mine 2", "Mine 2 copy", "+"]);
  click("Delete", item());
  expect(themeSetting.theme.name).toBe("Mine 2 copy");
  click("Delete", item());
  expect(themeSetting.theme.name).toBe("Excalidraw");
  expect(radios(cards)[0]!.checked).toBe(true);
});

it("offers Duplicate but not Edit or Delete on provided Themes", async () => {
  const { cards } = await setup();
  const first = cards.element.querySelector(".theme-item")!;
  expect(Array.from(first.querySelectorAll("button"), (b) => b.textContent)).toEqual(["Duplicate"]);
});

it("suffixes a name taken by a provided Theme", async () => {
  const { cards, themeSetting } = await setup();
  create(cards, "Mint");
  click("Done", cards.element);
  expect(themeSetting.theme.name).toBe("Mint 2");
});

it("shows no contrast ratio in the editor", async () => {
  const { cards } = await setup();
  click("New Theme");
  expect(cards.element.textContent).not.toMatch(/\d:1|contrast/i);
});

it("keeps the name the editor opened with when it is cleared", async () => {
  const { cards, themeSetting } = await setup();
  create(cards, "  ");
  click("Done", cards.element);
  expect(themeSetting.theme.name).toBe("Excalidraw copy");
});

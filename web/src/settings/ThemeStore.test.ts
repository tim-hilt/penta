import { describe, expect, it, vi } from "vitest";
import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import { excalidraw, providedThemes } from "./Theme";
import { ThemeStore } from "./ThemeStore";

const memory = (): SettingsStorage => {
  const values = new Map<string, string>();
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
  };
};

describe("the Custom Theme store", () => {
  it("starts with the provided Themes only", () => {
    const store = new ThemeStore(memory());
    expect(store.custom).toEqual([]);
    expect(store.all).toEqual(providedThemes);
  });

  it("drafts a copy of a Theme named '<Name> copy' with its colours and a new id", () => {
    const mint = providedThemes.find((t) => t.name === "Mint")!;
    const draft = new ThemeStore(memory()).draft(mint);
    expect(draft).toMatchObject({
      name: "Mint copy",
      light: mint.light,
      dark: mint.dark,
    });
    expect(draft.id).not.toBe(mint.id);
  });

  it("saves a Custom Theme, trimming its name, and keeps it across a reload", () => {
    const storage = memory();
    const store = new ThemeStore(storage);
    const saved = store.save({ ...store.draft(excalidraw), name: "  Mine  " });
    expect(saved.name).toBe("Mine");
    expect(new ThemeStore(storage).find(saved.id)).toEqual(saved);
  });

  it("replaces a saved Theme with the same id instead of adding one", () => {
    const store = new ThemeStore(memory());
    const saved = store.save(store.draft(excalidraw));
    store.save({ ...saved, name: "Renamed" });
    expect(store.custom.map((t) => t.name)).toEqual(["Renamed"]);
  });

  it("suffixes a name taken by a provided or custom Theme, ignoring case", () => {
    const store = new ThemeStore(memory());
    const first = store.save({ ...store.draft(excalidraw), name: "mint" });
    const second = store.save({ ...store.draft(excalidraw), name: "Mine" });
    const third = store.save({ ...store.draft(excalidraw), name: "MINE" });
    const fourth = store.save({ ...store.draft(excalidraw), name: "Mine" });
    expect([first.name, second.name, third.name, fourth.name]).toEqual([
      "mint 2",
      "Mine",
      "MINE 2",
      "Mine 3",
    ]);
  });

  it("does not clash a Theme with its own name when it is saved again", () => {
    const store = new ThemeStore(memory());
    const saved = store.save({ ...store.draft(excalidraw), name: "Mine" });
    expect(store.save(saved).name).toBe("Mine");
  });

  it("keeps the old name when the new one is blank", () => {
    const store = new ThemeStore(memory());
    const saved = store.save({ ...store.draft(excalidraw), name: "Mine" });
    expect(store.save({ ...saved, name: "   " }).name).toBe("Mine");
  });

  it("calls a blank new Theme 'Theme'", () => {
    const store = new ThemeStore(memory());
    expect(store.save({ ...store.draft(excalidraw), name: " " }).name).toBe("Theme");
  });

  it("removes Custom Themes but never provided ones", () => {
    const storage = memory();
    const store = new ThemeStore(storage);
    const saved = store.save(store.draft(excalidraw));
    store.remove(providedThemes[1]!.id);
    store.remove(saved.id);
    expect(store.find(saved.id)).toBeUndefined();
    expect(store.all).toEqual(providedThemes);
    expect(new ThemeStore(storage).custom).toEqual([]);
  });

  it("ignores stored garbage", () => {
    const storage = memory();
    storage.setItem("customThemes", '[{"id":"x"},{"nope":1}]');
    expect(new ThemeStore(storage).custom).toEqual([]);
    storage.setItem("customThemes", "not json");
    expect(new ThemeStore(storage).custom).toEqual([]);
  });

  it("tells subscribers of changes, until they stop", () => {
    const store = new ThemeStore(memory());
    const changed = vi.fn();
    const stop = store.subscribe(changed);
    const saved = store.save(store.draft(excalidraw));
    stop();
    store.remove(saved.id);
    expect(changed).toHaveBeenCalledTimes(1);
  });
});

import { describe, expect, it, vi } from "vitest";
import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import { excalidraw, providedThemes } from "./Theme";
import { ThemeSetting } from "./ThemeSetting";

const memory = (): SettingsStorage => {
  const values = new Map<string, string>();
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
  };
};

describe("the Theme setting", () => {
  it("is Excalidraw until the user picks one", () => {
    expect(new ThemeSetting(memory()).theme).toBe(excalidraw);
  });

  it("keeps a picked Theme per Device", () => {
    const storage = memory();
    new ThemeSetting(storage).theme = providedThemes[3]!;
    expect(new ThemeSetting(storage).theme).toBe(providedThemes[3]);
  });

  it("is Excalidraw when an unknown id is stored", () => {
    const storage = memory();
    storage.setItem("theme", "gone");
    expect(new ThemeSetting(storage).theme).toBe(excalidraw);
  });

  it("tells subscribers of a change, until they stop", () => {
    const setting = new ThemeSetting(memory());
    const changed = vi.fn();
    const stop = setting.subscribe(changed);
    setting.theme = providedThemes[1]!;
    stop();
    setting.theme = providedThemes[2]!;
    expect(changed).toHaveBeenCalledTimes(1);
  });
});

describe("the Theme setting with Custom Themes", () => {
  const custom = () => {
    const storage = memory();
    const setting = new ThemeSetting(storage);
    const theme = setting.store.save(setting.store.draft(excalidraw));
    return { storage, setting, theme };
  };

  it("keeps a chosen Custom Theme across a reload", () => {
    const { storage, setting, theme } = custom();
    setting.theme = theme;
    expect(new ThemeSetting(storage).theme).toEqual(theme);
  });

  it("falls back to Excalidraw, telling subscribers, when the chosen Theme is deleted", () => {
    const { setting, theme } = custom();
    setting.theme = theme;
    const changed = vi.fn();
    setting.subscribe(changed);
    setting.store.remove(theme.id);
    expect(setting.theme).toBe(excalidraw);
    expect(changed).toHaveBeenCalled();
  });

  it("shows a previewed Theme until the preview ends", () => {
    const { setting, theme } = custom();
    const changed = vi.fn();
    setting.subscribe(changed);
    setting.preview(theme);
    expect(setting.theme).toBe(theme);
    setting.preview(null);
    expect(setting.theme).toBe(excalidraw);
    expect(changed).toHaveBeenCalledTimes(2);
  });
});

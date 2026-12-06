import { describe, expect, it, vi } from "vitest";
import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import { penta, providedThemes } from "./Theme";
import { MemoryStorage } from "../storage/MemoryStorage";
import { ThemeSetting } from "./ThemeSetting";
import { ThemeStore } from "./ThemeStore";

const memory = (): SettingsStorage => {
  const values = new Map<string, string>();
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
  };
};

/** The setting over `storage`, with the Custom Themes in `files`. */
const open = async (storage = memory(), files = new MemoryStorage()) =>
  new ThemeSetting(storage, await ThemeStore.open(files));

describe("the Theme setting", () => {
  it("is Penta until the user picks one", async () => {
    expect((await open()).theme).toBe(penta);
  });

  it("keeps a picked Theme per Device", async () => {
    const storage = memory();
    (await open(storage)).theme = providedThemes[3]!;
    expect((await open(storage)).theme).toBe(providedThemes[3]);
  });

  it("is Penta when an unknown id is stored", async () => {
    const storage = memory();
    storage.setItem("theme", "gone");
    expect((await open(storage)).theme).toBe(penta);
  });

  it("tells subscribers of a change, until they stop", async () => {
    const setting = await open();
    const changed = vi.fn();
    const stop = setting.subscribe(changed);
    setting.theme = providedThemes[1]!;
    stop();
    setting.theme = providedThemes[2]!;
    expect(changed).toHaveBeenCalledTimes(1);
  });
});

describe("the Theme setting with Custom Themes", () => {
  const custom = async () => {
    const [storage, files] = [memory(), new MemoryStorage()];
    const setting = await open(storage, files);
    const theme = setting.store.save(setting.store.draft(penta));
    await setting.store.saving;
    return { storage, files, setting, theme };
  };

  it("keeps a chosen Custom Theme across a reload", async () => {
    const { storage, files, setting, theme } = await custom();
    setting.theme = theme;
    expect((await open(storage, files)).theme).toEqual(theme);
  });

  it("falls back to Penta, telling subscribers, when the chosen Theme is deleted", async () => {
    const { setting, theme } = await custom();
    setting.theme = theme;
    const changed = vi.fn();
    setting.subscribe(changed);
    setting.store.remove(theme.id);
    expect(setting.theme).toBe(penta);
    expect(changed).toHaveBeenCalled();
  });

  it("shows a previewed Theme until the preview ends", async () => {
    const { setting, theme } = await custom();
    const changed = vi.fn();
    setting.subscribe(changed);
    setting.preview(theme);
    expect(setting.theme).toBe(theme);
    setting.preview(null);
    expect(setting.theme).toBe(penta);
    expect(changed).toHaveBeenCalledTimes(2);
  });

  it("falls back to Penta when another Device deleted the chosen Theme", async () => {
    const { files, setting, theme } = await custom();
    setting.theme = theme;
    await files.remove(`Themes/${theme.id}.json`);
    await setting.store.reload();
    expect(setting.theme).toBe(penta);
  });
});

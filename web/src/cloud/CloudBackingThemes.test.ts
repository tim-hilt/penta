import { readFileSync } from "node:fs";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { type Core, loadCore } from "../core/Core";
import { DrawingStore } from "../drawings/gallery/DrawingStore";
import { excalidraw } from "../settings/Theme";
import { ThemeSetting } from "../settings/ThemeSetting";
import { ThemeStore } from "../settings/ThemeStore";
import { MemoryStorage } from "../storage/MemoryStorage";
import { CloudBacking } from "./CloudBacking";
import { MemoryWebDav } from "./MemoryWebDav";

const generated = new URL("../../generated/", import.meta.url);
let core: Core;
beforeAll(async () => {
  core = await loadCore(readFileSync(new URL("pkm_web_bg.wasm", generated)));
});

const url = "https://dav.example/dav";
let server: MemoryWebDav;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "Date"] });
  server = new MemoryWebDav(url);
});
afterEach(() => vi.useRealTimers());

const flush = () => new Promise((resolve) => setImmediate(resolve));

async function advance(ms: number): Promise<void> {
  vi.advanceTimersByTime(ms);
  await flush();
}

const settings = () => {
  const values = new Map<string, string>();
  return {
    getItem: (key: string) => values.get(key) ?? null,
    setItem: (key: string, value: string) => void values.set(key, value),
  };
};

/** A Device, Connected, wired as the app wires it. */
async function device() {
  const storage = new MemoryStorage();
  const cloud = await CloudBacking.open(
    core,
    storage,
    server.cachingFetch(),
    new DrawingStore(storage, core),
  );
  const themes = await ThemeStore.open(storage);
  themes.onSaved = () => cloud.themesSaved();
  cloud.onThemesChanged(() => void themes.reload());
  const setting = new ThemeSetting(settings(), themes);
  await cloud.connect(url, "user", "secret");
  await advance(0);
  return { cloud, themes, setting };
}

/** A Sync step now, as when the tab comes back to the front. */
async function sync({ cloud }: { cloud: CloudBacking }): Promise<void> {
  cloud.setVisible(false);
  cloud.setVisible(true);
  await advance(0);
}

const settle = () => advance(10_000);

describe("the Custom Themes", () => {
  it("reach another Device, and a deletion there falls back to Excalidraw here", async () => {
    const browser = await device();
    const tablet = await device();
    const mine = browser.themes.save({ ...browser.themes.draft(excalidraw), name: "Mine" });
    browser.setting.theme = mine;
    await browser.themes.saving;
    await settle();
    expect([...server.contents("pkm/Themes").keys()]).toEqual([`${mine.id}.json`]);

    await sync(tablet);
    expect(tablet.themes.custom).toEqual([mine]);

    tablet.themes.remove(mine.id);
    await tablet.themes.saving;
    await settle();
    await sync(browser);
    expect(browser.themes.custom).toEqual([]);
    expect(browser.setting.theme).toBe(excalidraw);
  });

  it("resolve edits on two Devices to the later one", async () => {
    const browser = await device();
    const tablet = await device();
    const mine = browser.themes.save({ ...browser.themes.draft(excalidraw), name: "Mine" });
    await browser.themes.saving;
    await settle();
    await sync(tablet);

    tablet.themes.save({ ...mine, name: "Tablet" });
    await advance(1);
    browser.themes.save({ ...mine, name: "Browser" });
    await Promise.all([tablet.themes.saving, browser.themes.saving]);
    await sync(tablet);
    await sync(browser);
    await sync(tablet);
    expect(browser.themes.custom.map((t) => t.name)).toEqual(["Browser"]);
    expect(tablet.themes.custom.map((t) => t.name)).toEqual(["Browser"]);
  });
});

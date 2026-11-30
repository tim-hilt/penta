import { describe, expect, it, vi } from "vitest";
import { MemoryStorage } from "../storage/MemoryStorage";
import { excalidraw, providedThemes } from "./Theme";
import { ThemeStore } from "./ThemeStore";

const text = (bytes: Uint8Array | undefined) => new TextDecoder().decode(bytes);
const bytes = (value: string) => new TextEncoder().encode(value);

describe("the Custom Theme store", () => {
  it("starts with the provided Themes only", async () => {
    const store = await ThemeStore.open(new MemoryStorage());
    expect(store.custom).toEqual([]);
    expect(store.all).toEqual(providedThemes);
  });

  it("drafts a copy of a Theme named '<Name> copy' with its colours and a new id", async () => {
    const mint = providedThemes.find((t) => t.name === "Mint")!;
    const draft = (await ThemeStore.open(new MemoryStorage())).draft(mint);
    expect(draft).toMatchObject({
      name: "Mint copy",
      light: mint.light,
      dark: mint.dark,
    });
    expect(draft.id).not.toBe(mint.id);
  });

  it("saves a Custom Theme, trimming its name, and keeps it across a reload", async () => {
    const storage = new MemoryStorage();
    const store = await ThemeStore.open(storage);
    const saved = store.save({ ...store.draft(excalidraw), name: "  Mine  " });
    await store.saving;
    expect(saved.name).toBe("Mine");
    expect((await ThemeStore.open(storage)).find(saved.id)).toEqual(saved);
  });

  it("writes one file per Theme, stamped with when it was saved, for Sync", async () => {
    vi.useFakeTimers({ toFake: ["Date"], now: 1234 });
    const storage = new MemoryStorage();
    const store = await ThemeStore.open(storage);
    const saved = store.save({ ...store.draft(excalidraw), name: "Mine" });
    await store.saving;
    vi.useRealTimers();
    expect(JSON.parse(text(await storage.read(`Themes/${saved.id}.json`)))).toEqual({
      ...saved,
      updated: 1234,
    });
  });

  it("tells Sync after each write", async () => {
    const store = await ThemeStore.open(new MemoryStorage());
    const saved = vi.fn();
    store.onSaved = saved;
    store.remove(store.save(store.draft(excalidraw)).id);
    await store.saving;
    expect(saved).toHaveBeenCalledTimes(2);
  });

  it("replaces a saved Theme with the same id instead of adding one", async () => {
    const store = await ThemeStore.open(new MemoryStorage());
    const saved = store.save(store.draft(excalidraw));
    store.save({ ...saved, name: "Renamed" });
    expect(store.custom.map((t) => t.name)).toEqual(["Renamed"]);
  });

  it("suffixes a name taken by a provided or custom Theme, ignoring case", async () => {
    const store = await ThemeStore.open(new MemoryStorage());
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

  it("does not clash a Theme with its own name when it is saved again", async () => {
    const store = await ThemeStore.open(new MemoryStorage());
    const saved = store.save({ ...store.draft(excalidraw), name: "Mine" });
    expect(store.save(saved).name).toBe("Mine");
  });

  it("calls a blank Theme 'Theme'", async () => {
    const store = await ThemeStore.open(new MemoryStorage());
    expect(store.save({ ...store.draft(excalidraw), name: " " }).name).toBe("Theme");
  });

  it("removes Custom Themes and their files, but never provided ones", async () => {
    const storage = new MemoryStorage();
    const store = await ThemeStore.open(storage);
    const saved = store.save(store.draft(excalidraw));
    store.remove(providedThemes[1]!.id);
    store.remove(saved.id);
    await store.saving;
    expect(store.find(saved.id)).toBeUndefined();
    expect(store.all).toEqual(providedThemes);
    expect(await storage.files("Themes")).toEqual([]);
  });

  it("reads again what Sync changed, and tells subscribers", async () => {
    const storage = new MemoryStorage();
    const store = await ThemeStore.open(storage);
    const elsewhere = await ThemeStore.open(storage);
    const saved = elsewhere.save({ ...elsewhere.draft(excalidraw), name: "Mine" });
    await elsewhere.saving;
    const changed = vi.fn();
    store.subscribe(changed);
    await store.reload();
    expect(store.custom).toEqual([saved]);
    expect(changed).toHaveBeenCalledTimes(1);
  });

  it("ignores files that are no Custom Theme of their name", async () => {
    const storage = new MemoryStorage();
    const variant = { background: "#ffffff", text: "#000000" };
    const theme = (id: string) =>
      bytes(JSON.stringify({ id, name: "X", updated: 1, light: variant, dark: variant }));
    await storage.write("Themes/a.json", bytes('{"id":"a"}'));
    await storage.write("Themes/b.json", bytes("not json"));
    await storage.write("Themes/c.json", theme("other"));
    await storage.write("Themes/mint.json", theme("mint"));
    await storage.write("Themes/d.json", theme("d"));
    expect((await ThemeStore.open(storage)).custom.map((t) => t.id)).toEqual(["d"]);
  });

  it("tells subscribers of changes, until they stop", async () => {
    const store = await ThemeStore.open(new MemoryStorage());
    const changed = vi.fn();
    const stop = store.subscribe(changed);
    const saved = store.save(store.draft(excalidraw));
    stop();
    store.remove(saved.id);
    expect(changed).toHaveBeenCalledTimes(1);
  });
});

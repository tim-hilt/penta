import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { loadCore } from "../core/Core";
import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import { AccentColor } from "./AccentColor";

const generated = new URL("../../generated/", import.meta.url);
beforeAll(async () => {
  await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)));
});

const memory = (): SettingsStorage => {
  const values = new Map<string, string>();
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
  };
};

describe("the Accent Color setting", () => {
  it("is forest green until the user picks a colour", () => {
    const accent = new AccentColor(memory());
    expect([accent.color, accent.isDefault]).toEqual(["#2d6a4f", true]);
  });

  it("keeps a picked colour per Device", () => {
    const storage = memory();
    new AccentColor(storage).color = "#d6336c";
    const reopened = new AccentColor(storage);
    expect([reopened.color, reopened.isDefault]).toEqual(["#d6336c", false]);
  });

  it("is forest green when something else than a colour is stored", () => {
    const storage = memory();
    storage.setItem("accent", "mint");
    expect(new AccentColor(storage).color).toBe("#2d6a4f");
  });

  it("goes back to forest green on reset", () => {
    const accent = new AccentColor(memory());
    accent.color = "#d6336c";
    accent.reset();
    expect(accent.isDefault).toBe(true);
  });

  it("tells subscribers of a pick, until they stop", () => {
    const accent = new AccentColor(memory());
    const changed = vi.fn();
    const stop = accent.subscribe(changed);
    accent.color = "#d6336c";
    stop();
    accent.color = "#1971c2";
    expect(changed).toHaveBeenCalledTimes(1);
  });
});

import { describe, expect, it } from "vitest";
import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import { RecentItems } from "./RecentItems";

const memory = (): SettingsStorage => {
  const values = new Map<string, string>();
  return { getItem: (k) => values.get(k) ?? null, setItem: (k, v) => void values.set(k, v) };
};

const note = (id: string) => ({ context: "notes" as const, id });

describe("recently opened Items", () => {
  it("lists the newest first, each once", () => {
    const recent = new RecentItems(memory());
    recent.record(note("a"));
    recent.record({ context: "tasks", id: "b" });
    recent.record(note("a"));
    expect(recent.items()).toEqual([note("a"), { context: "tasks", id: "b" }]);
  });

  it("keeps a short list per storage", () => {
    const storage = memory();
    const recent = new RecentItems(storage);
    for (let i = 0; i < 20; i++) recent.record(note(String(i)));
    expect(recent.items()).toHaveLength(8);
    expect(recent.items()[0]).toEqual(note("19"));
    expect(new RecentItems(storage).items()).toEqual(recent.items());
  });

  it("starts empty when what is stored is unreadable", () => {
    const storage = memory();
    storage.setItem("recentItems", "{nope");
    expect(new RecentItems(storage).items()).toEqual([]);
    storage.setItem("recentItems", '[1,{"context":"notes"}]');
    expect(new RecentItems(storage).items()).toEqual([]);
  });
});

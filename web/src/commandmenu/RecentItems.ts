import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import type { ItemContext } from "./CommandMenuModel";

/** An Item opened from the Command Menu. */
export interface ItemRef {
  context: ItemContext;
  id: string;
}

/** Where the list is kept in the settings. */
const key = "recentItems";

/** How many Items are kept: a list to glance at, not to scroll. */
const MAX = 8;

/** The Items opened last, newest first, kept per Device in the browser's local storage like the chosen Theme. */
export class RecentItems {
  constructor(private readonly storage: SettingsStorage) {}

  /** The Items, newest first; none if nothing is stored or it can't be read. */
  items(): ItemRef[] {
    try {
      const stored: unknown = JSON.parse(this.storage.getItem(key) ?? "[]");
      if (!Array.isArray(stored)) return [];
      return stored.filter(
        (item): item is ItemRef =>
          typeof item?.context === "string" && typeof item?.id === "string",
      );
    } catch {
      return [];
    }
  }

  /** Puts `item` first, once, and forgets the oldest beyond the limit. */
  record(item: ItemRef): void {
    const others = this.items().filter((i) => i.context !== item.context || i.id !== item.id);
    this.storage.setItem(key, JSON.stringify([item, ...others].slice(0, MAX)));
  }
}

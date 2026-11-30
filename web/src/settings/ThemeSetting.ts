import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import { type Theme, themeNamed } from "./Theme";

/** Where the chosen Theme's id is kept in the settings. */
const key = "theme";

/**
 * The chosen Theme, kept per Device in the browser's local storage like the
 * Appearance. Excalidraw until one is chosen, or when the stored id is unknown.
 */
export class ThemeSetting {
  private readonly listeners = new Set<() => void>();

  constructor(private readonly storage: SettingsStorage) {}

  get theme(): Theme {
    return themeNamed(this.storage.getItem(key));
  }

  set theme(theme: Theme) {
    this.storage.setItem(key, theme.id);
    // A copy: a listener may subscribe another while being told.
    for (const listener of Array.from(this.listeners)) listener();
  }

  /** Calls `listener` whenever a Theme is chosen; returns what stops that. */
  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  }
}

import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import { excalidraw, type Theme } from "./Theme";
import type { ThemeStore } from "./ThemeStore";

/** Where the chosen Theme's id is kept in the settings. */
const key = "theme";

/**
 * The chosen Theme, kept per Device in the browser's local storage like the
 * Appearance. Excalidraw until one is chosen, or when the stored id is unknown
 * or its Custom Theme was deleted, here or on another Device. A Theme can be previewed over the choice
 * (live editing) without keeping it.
 */
export class ThemeSetting {
  private readonly listeners = new Set<() => void>();
  private previewed: Theme | null = null;

  constructor(
    private readonly storage: SettingsStorage,
    readonly store: ThemeStore,
  ) {
    store.subscribe(() => this.notify());
  }

  get theme(): Theme {
    return this.previewed ?? this.chosen;
  }

  /** The chosen Theme, whatever is previewed. */
  get chosen(): Theme {
    return this.store.find(this.storage.getItem(key)) ?? excalidraw;
  }

  set theme(theme: Theme) {
    this.storage.setItem(key, theme.id);
    this.notify();
  }

  /** Shows `theme` instead of the choice until called with `null`. */
  preview(theme: Theme | null): void {
    this.previewed = theme;
    this.notify();
  }

  /** Calls `listener` whenever the shown Theme may have changed; returns what stops that. */
  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  }

  private notify(): void {
    // A copy: a listener may subscribe another while being told.
    for (const listener of Array.from(this.listeners)) listener();
  }
}

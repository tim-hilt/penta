import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";
import { providedThemes, type Theme, type Variant } from "./Theme";

/** Where the Custom Themes are kept in the settings. */
const key = "customThemes";

const isHex = (value: unknown): value is string =>
  typeof value === "string" && /^#[0-9a-f]{6}$/i.test(value);

const isVariant = (value: any): value is Variant => isHex(value?.background) && isHex(value?.text);

const isTheme = (value: any): value is Theme =>
  typeof value?.id === "string" &&
  typeof value?.name === "string" &&
  isVariant(value.light) &&
  isVariant(value.dark);

/**
 * The user's Custom Themes, kept in the browser's local storage. Together with
 * the provided Themes they are everything a Theme can be chosen from. Names are
 * trimmed and unique; provided Themes can be neither saved over nor removed.
 */
export class ThemeStore {
  private themes: Theme[];
  private readonly listeners = new Set<() => void>();

  constructor(private readonly storage: SettingsStorage) {
    this.themes = ThemeStore.load(storage);
  }

  private static load(storage: SettingsStorage): Theme[] {
    try {
      const stored: unknown = JSON.parse(storage.getItem(key) ?? "[]");
      return Array.isArray(stored) ? stored.filter(isTheme) : [];
    } catch {
      return [];
    }
  }

  get custom(): readonly Theme[] {
    return this.themes;
  }

  /** The provided Themes, then the Custom ones. */
  get all(): readonly Theme[] {
    return [...providedThemes, ...this.themes];
  }

  find(id: string | null): Theme | undefined {
    return this.all.find((t) => t.id === id);
  }

  /** An unsaved copy of `theme` named '<Name> copy', for the editor to change and `save`. */
  draft(theme: Theme): Theme {
    const { light, dark } = theme;
    return {
      id: `custom-${crypto.randomUUID()}`,
      name: `${theme.name} copy`,
      light,
      dark,
    };
  }

  /**
   * Saves `theme`, replacing the Custom Theme with its id. A blank name keeps
   * the old one (or the draft's); a name taken by another Theme gets a number
   * from 2. Returns what was stored.
   */
  save(theme: Theme): Theme {
    const existing = this.themes.find((t) => t.id === theme.id);
    const wanted = theme.name.trim() || existing?.name || "Theme";
    const taken = new Set(
      this.all.filter((t) => t.id !== theme.id).map((t) => t.name.toLowerCase()),
    );
    let name = wanted;
    for (let n = 2; taken.has(name.toLowerCase()); n++) name = `${wanted} ${n}`;
    const saved = { ...theme, name };
    this.themes = existing
      ? this.themes.map((t) => (t.id === saved.id ? saved : t))
      : [...this.themes, saved];
    this.persist();
    return saved;
  }

  /** Removes the Custom Theme `id`; provided Themes stay. */
  remove(id: string): void {
    if (!this.themes.some((t) => t.id === id)) return;
    this.themes = this.themes.filter((t) => t.id !== id);
    this.persist();
  }

  /** Calls `listener` whenever the Custom Themes change; returns what stops that. */
  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  }

  private persist(): void {
    this.storage.setItem(key, JSON.stringify(this.themes));
    for (const listener of Array.from(this.listeners)) listener();
  }
}

import { defaultAccent } from "../core/Core";
import type { SettingsStorage } from "../drawings/chrome/DrawingSettings";

/** Where the choice is kept in the settings. */
const key = "accent";

/** `0xRRGGBB` as `#rrggbb`. */
export const hex = (rgb: number): string => `#${rgb.toString(16).padStart(6, "0")}`;

/**
 * The Accent Color setting as `#rrggbb`, kept per Device in the browser's local
 * storage: the colour as picked, not the shade a mode shows it in (see
 * `chromeColors`). Forest green until one is picked. Needs the core loaded.
 */
export class AccentColor {
  private readonly listeners = new Set<() => void>();

  constructor(private readonly storage: SettingsStorage) {}

  /** The picked colour; the default when none (or not a colour) is stored. */
  get color(): string {
    const stored = this.storage.getItem(key);
    return stored && /^#[0-9a-f]{6}$/i.test(stored) ? stored.toLowerCase() : hex(defaultAccent());
  }

  set color(color: string) {
    this.storage.setItem(key, color);
    for (const listener of Array.from(this.listeners)) listener();
  }

  get isDefault(): boolean {
    return this.color === hex(defaultAccent());
  }

  reset(): void {
    this.color = hex(defaultAccent());
  }

  /** Calls `listener` whenever a colour is picked; returns what stops that. */
  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  }
}

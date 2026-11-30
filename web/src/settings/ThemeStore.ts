import type { FileStorage } from "../storage/FileStorage";
import { providedThemes, type Theme, type Variant } from "./Theme";

/** The folder of the Custom Theme files, which Cloud Backing Syncs. */
const folder = "Themes";

const isHex = (value: unknown): value is string =>
  typeof value === "string" && /^#[0-9a-f]{6}$/i.test(value);

const isVariant = (value: any): value is Variant => isHex(value?.background) && isHex(value?.text);

/** The Custom Theme in the file `name`; none if it holds none, or one whose id isn't its name. */
function parse(name: string, bytes: Uint8Array): Theme | undefined {
  try {
    const { id, name: title, light, dark } = JSON.parse(new TextDecoder().decode(bytes));
    const valid =
      typeof id === "string" &&
      name === `${id}.json` &&
      !providedThemes.some((t) => t.id === id) &&
      typeof title === "string" &&
      isVariant(light) &&
      isVariant(dark);
    return valid ? { id, name: title, light, dark } : undefined;
  } catch {
    return undefined;
  }
}

const byName = (a: Theme, b: Theme) => a.name.localeCompare(b.name);

async function load(storage: FileStorage): Promise<Theme[]> {
  const themes: Theme[] = [];
  for (const { name } of await storage.files(folder)) {
    const bytes = await storage.read(`${folder}/${name}`);
    const theme = bytes && parse(name, bytes);
    if (theme) themes.push(theme);
  }
  return themes.sort(byName);
}

/**
 * The user's Custom Themes, one file each in `Themes/<id>.json` in the format
 * of `crates/base/src/themes.rs`, whose `updated` decides which edit wins when
 * Sync meets two. Together with the provided Themes they are everything a Theme
 * can be chosen from. Names are trimmed and unique; provided Themes can be
 * neither saved over nor removed. Changes show at once and are written one
 * after another.
 */
export class ThemeStore {
  private readonly listeners = new Set<() => void>();
  /** The writes in progress: each waits for the one before. */
  private writing: Promise<void> = Promise.resolve();

  /** Called after a file was written or removed, for Sync to follow. */
  onSaved: () => void = () => {};

  private constructor(
    private readonly storage: FileStorage,
    private themes: Theme[],
  ) {}

  static async open(storage: FileStorage): Promise<ThemeStore> {
    return new ThemeStore(storage, await load(storage));
  }

  /** Reads the files again, after Sync or another tab changed them. */
  async reload(): Promise<void> {
    await this.writing;
    this.themes = await load(this.storage);
    this.notify();
  }

  /** Settles when every change is written. */
  get saving(): Promise<void> {
    return this.writing;
  }

  /** The Custom Themes, by name. */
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
   * Saves `theme`, replacing the Custom Theme with its id. A blank name becomes
   * "Theme"; a name taken by another Theme, ignoring case, gets a number from
   * 2. Returns what was stored.
   */
  save(theme: Theme): Theme {
    const wanted = theme.name.trim() || "Theme";
    const taken = new Set(
      this.all.filter((t) => t.id !== theme.id).map((t) => t.name.toLowerCase()),
    );
    let name = wanted;
    for (let n = 2; taken.has(name.toLowerCase()); n++) name = `${wanted} ${n}`;
    const { id, light, dark } = theme;
    const saved = { id, name, light, dark };
    const file = JSON.stringify({ id, name, updated: Date.now(), light, dark });
    this.themes = [...this.themes.filter((t) => t.id !== id), saved].sort(byName);
    this.write(() => this.storage.write(this.path(id), new TextEncoder().encode(file)));
    return saved;
  }

  /** Removes the Custom Theme `id`; provided Themes stay. */
  remove(id: string): void {
    if (!this.themes.some((t) => t.id === id)) return;
    this.themes = this.themes.filter((t) => t.id !== id);
    this.write(() => this.storage.remove(this.path(id)));
  }

  /** Calls `listener` whenever the Custom Themes change; returns what stops that. */
  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  }

  private path(id: string): string {
    return `${folder}/${id}.json`;
  }

  private write(change: () => Promise<void>): void {
    this.notify();
    this.writing = this.writing.then(change).then(() => this.onSaved());
  }

  private notify(): void {
    for (const listener of Array.from(this.listeners)) listener();
  }
}

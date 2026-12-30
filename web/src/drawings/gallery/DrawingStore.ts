import {
  type Core,
  type Viewport,
  drawingCopyName,
  drawingFileName,
  drawingNames,
  freeDrawingName,
  untitledDrawingName,
} from "../../core/Core";
import { holds } from "../../storage/contents";
import type { FileStamp, FileStorage, StoredFile } from "../../storage/FileStorage";

/** The part of the core that makes and reads Item IDs. */
export type ItemIds = Pick<
  Core,
  "drawingItemId" | "drawingWithItemId" | "newItemId" | "claimItemIds"
>;

/** A Drawing as listed in the Gallery. */
export interface Entry {
  /** `undefined` for a file that is not a Drawing, which cannot hold one. */
  itemId: string | undefined;
  name: string;
  /** Milliseconds since the epoch. */
  modified: number;
  /** The Item ID, or the name of a file that has none. */
  id: string;
}

/** A Drawing's file as Cloud Backing lists it. */
export interface DrawingFile {
  /** `<name>.excalidraw`. */
  file: string;
  /** Milliseconds since the epoch. */
  modified: number;
  /** In bytes. */
  size: number;
}

/** A name that is empty or would put the file somewhere else than in the store's folder. */
export class InvalidName extends Error {
  constructor(readonly name: string) {
    super(`“${name}” cannot be used as a name`);
  }
}

/** Another Drawing already has the name. */
export class NameTaken extends Error {
  constructor(readonly name: string) {
    super(`“${name}” already exists`);
  }
}

/** There is no Drawing of that name. */
export class NotFound extends Error {
  constructor(readonly name: string) {
    super(`there is no Drawing “${name}”`);
  }
}

/** What `DrawingStore.update` does: write these bytes, leave the file as it is, or remove the Drawing. */
export type Update = Uint8Array | "keep" | "remove";

const drawings = "Drawings";
const caches = "Caches";
const viewportFile = "viewport.json";
/** A cache file made of a Drawing's file: what it is, and the modification time it was made at. */
const stampedFile = /^(thumbnail(?:-dark)?|item-id)-(\d+)(\.png)?$/;

/**
 * The Drawings of this Device: `<name>.excalidraw` files in one folder of a
 * `FileStorage` (the Origin Private File System in the app; ADR-0003). The
 * file name is the Drawing's name. All file I/O lives here; the core only
 * sees bytes. A port of the Swift `DrawingStore`.
 *
 * A Drawing keeps its Item ID in its file (ADR-0019), so it survives renames,
 * and `list` gives every Drawing one.
 *
 * Whatever the app derives from a Drawing (viewport, thumbnail) is cached
 * beside the folder, in one subfolder per Drawing, so that the Drawings stay
 * plain files. A cache follows its Drawing when that is renamed and goes when
 * it is deleted; it is never copied. Nothing here watches the storage: only
 * Cloud Backing changes it besides the app, through the guarded writes below.
 *
 * Writes run one after the other, so that a Sync write checking what a file
 * holds never interleaves with a save.
 */
export class DrawingStore {
  /** Called after every change the app makes to a Drawing (not the ones Sync makes), so that Cloud Backing can Sync it. */
  onLocalChange?: () => void;
  private tail: Promise<unknown> = Promise.resolve();
  /** The Item IDs known since the page loaded, so that listing reads no file twice (the caches keep them for the next load); valid while the modification time is the one it was read at. */
  private readonly readItemIds = new Map<
    string,
    { modified: number; itemId: string | undefined }
  >();

  /** `onSave` is called after every write of a Drawing (the first one asks the browser for persistent storage). */
  constructor(
    private readonly storage: FileStorage,
    private readonly ids: ItemIds,
    private readonly onSave?: () => void,
  ) {}

  /**
   * The Drawings, last modified first. Gives each Drawing that has no Item ID
   * one (a Drawing saved by excalidraw.com or put into the folder by Sync),
   * and each of several Drawings with the same one but the oldest a new one
   * (a copy of a file); that rewrites their files.
   */
  list(): Promise<Entry[]> {
    return this.exclusively(async () => {
      const drawingFiles = (await this.entries()).reverse(); // oldest first
      const held: (string | undefined)[] = [];
      for (const { name, modified } of drawingFiles) held.push(await this.itemIdOf(name, modified));
      const claimed = this.ids.claimItemIds(held.map((id) => id ?? ""));
      let rewritten = false;
      for (const [at, itemId] of claimed.entries()) {
        if (itemId === "") continue;
        const file = drawingFiles[at];
        const modified = await this.give(itemId, file.name);
        // Not a Drawing: it holds none; each listing tries again, as it may have become one.
        this.readItemIds.set(file.name, {
          modified: modified ?? file.modified,
          itemId: modified === undefined ? undefined : itemId,
        });
        if (modified !== undefined) await this.cacheItemId(file.name, modified, itemId);
        held[at] = modified === undefined ? undefined : itemId;
        if (modified !== undefined) file.modified = modified;
        rewritten ||= modified !== undefined;
      }
      if (rewritten) this.onLocalChange?.();
      return drawingFiles
        .map(({ name, modified }, at) => entry(name, modified, held[at]))
        .sort(newestFirst);
    });
  }

  /** The name of the Drawing with the Item ID `id` (an `Entry.id`), `undefined` if there is none. */
  async nameOf(id: string): Promise<string | undefined> {
    return (await this.list()).find((entry) => entry.id === id)?.name;
  }

  /** The Drawings' names and modification times, last modified first; no Item IDs. */
  private async entries(): Promise<{ name: string; modified: number }[]> {
    const files = await this.listed();
    return files
      .map(({ name, modified }) => ({ name, modified }))
      .sort((a, b) => b.modified - a.modified || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
  }

  private async itemIdOf(name: string, modified: number): Promise<string | undefined> {
    const known = this.readItemIds.get(name);
    if (known?.modified === modified) return known.itemId;
    const cached = await this.storage.read(`${cacheFolder(name)}/item-id-${modified}`);
    let itemId = cached && new TextDecoder().decode(cached);
    if (itemId === undefined) {
      // The whole Drawing, many megabytes with images, and only this once.
      const bytes = await this.storage.read(path(name));
      itemId = bytes && this.ids.drawingItemId(bytes);
      if (itemId !== undefined) await this.cacheItemId(name, modified, itemId);
    }
    this.readItemIds.set(name, { modified, itemId });
    return itemId;
  }

  /** Failing costs only reading the Drawing again. */
  private async cacheItemId(name: string, modified: number, itemId: string): Promise<void> {
    await this.saveStamped(name, "item-id", modified, "", encode(itemId)).catch(() => {});
  }

  /** Writes `itemId` into the Drawing's file and returns its new modification time, `undefined` if that cannot be done. */
  private async give(itemId: string, name: string): Promise<number | undefined> {
    try {
      const bytes = await this.storage.read(path(name));
      if (!bytes) return undefined;
      const contents = this.ids.drawingWithItemId(bytes, itemId);
      return (await this.storage.write(path(name), contents)).modified;
    } catch {
      return undefined; // not a Drawing
    }
  }

  /**
   * Makes a new Drawing named "Untitled <date time>" (made distinct if that
   * name is taken) holding `contents`, and returns its name.
   */
  create(contents: Uint8Array, at: Date = new Date()): Promise<string> {
    const day = [at.getFullYear(), at.getMonth() + 1, at.getDate()] as const;
    const name = untitledDrawingName(...day, at.getHours(), at.getMinutes(), at.getSeconds());
    return this.add(contents, name);
  }

  /**
   * Makes a new Drawing holding `contents` named `name`, or "<name> 2",
   * "<name> 3", … if that is taken, and returns the name. Never replaces
   * another Drawing. It gets an Item ID if `contents` hold none.
   */
  add(contents: Uint8Array, name: string): Promise<string> {
    return this.exclusively(async () => {
      contents = this.ids.drawingItemId(contents) ? contents : this.withNewItemId(contents);
      const distinct = await this.freeName(name.trim());
      // Left by a Drawing of that name that went without the store knowing.
      await this.storage.remove(cacheFolder(distinct));
      await this.write(contents, distinct);
      this.onLocalChange?.();
      return distinct;
    });
  }

  /** The bytes of the Drawing. */
  async open(name: string): Promise<Uint8Array> {
    return (await this.existing(name)).bytes();
  }

  /** The Drawing's file, not read yet, whose stamp tells whether it was written since; `undefined` if there is none. */
  async file(name: string): Promise<StoredFile | undefined> {
    return this.storage.file(path(name));
  }

  private async existing(name: string): Promise<StoredFile> {
    const file = await this.file(name);
    if (!file) throw new NotFound(name);
    return file;
  }

  /** Writes the Drawing: the file is whole with either the old or the new contents. */
  save(contents: Uint8Array, name: string): Promise<void> {
    return this.exclusively(async () => {
      await this.write(contents, name);
      this.onLocalChange?.();
    });
  }

  /**
   * Does to the Drawing what `next` decides on seeing its file as it is at this
   * moment (`undefined`: there is none), and gives the stamp the file has then.
   * No other write comes in between, so a Sync write is either seen by `next`
   * or finds the file changed.
   */
  update(
    name: string,
    next: (current: StoredFile | undefined) => Promise<Update>,
  ): Promise<FileStamp | undefined> {
    return this.exclusively(async () => {
      const current = await this.file(name);
      const update = await next(current);
      if (update === "keep") return current;
      if (update !== "remove") {
        const stamp = await this.write(update, name);
        this.onLocalChange?.();
        return stamp;
      }
      if (current) await this.remove(name);
      return undefined;
    });
  }

  /**
   * Gives the Drawing another name and returns it (the given one without
   * surrounding whitespace). Throws `NameTaken` rather than replace another
   * Drawing; the same name is fine.
   */
  rename(name: string, newName: string): Promise<string> {
    return this.exclusively(async () => {
      newName = validated(newName.trim());
      await this.existing(name);
      if (newName === name) return name;
      if ((await this.freeName(newName, name)) !== newName) throw new NameTaken(newName);
      await this.move(name, newName);
      return newName;
    });
  }

  /** Gives the Drawing the name `base`, or the first of "<base> 2", … no other Drawing has, and returns it. */
  renameDistinct(name: string, base: string): Promise<string> {
    return this.exclusively(async () => {
      const newName = await this.freeName(base.trim(), name);
      if (newName !== name) await this.move(name, newName);
      return newName;
    });
  }

  private async move(name: string, newName: string): Promise<void> {
    const file = await this.existing(name);
    const { modified } = await this.storage.write(path(newName), await file.bytes());
    await this.storage.remove(path(name));
    await this.moveCaches({ name, modified: file.modified }, { name: newName, modified });
    this.onLocalChange?.();
  }

  /** Copies the Drawing under a distinct name ("<name> copy", "<name> copy 2", …) with an Item ID of its own, and returns the name. */
  async duplicate(name: string): Promise<string> {
    return this.add(this.withNewItemId(await this.open(name)), drawingCopyName(name));
  }

  /** `contents` with a new Item ID; as they are if they are no Drawing. */
  private withNewItemId(contents: Uint8Array): Uint8Array {
    try {
      return this.ids.drawingWithItemId(contents, this.ids.newItemId());
    } catch {
      return contents;
    }
  }

  /** Removes the Drawing and its caches. There is no way back. */
  delete(name: string): Promise<void> {
    return this.exclusively(async () => {
      await this.existing(name);
      await this.remove(name);
    });
  }

  private async remove(name: string): Promise<void> {
    await this.storage.remove(path(name));
    await this.storage.remove(cacheFolder(name));
    this.onLocalChange?.();
  }

  // What Cloud Backing needs: the Drawings as files, and writes that happen
  // only if the file still holds what Sync read. Names that cannot be a
  // Drawing's here (empty, with a slash, a leading dot) are not listed, read
  // or written; the writes then report that nothing happened.

  /** The Drawings' files with their modification times and sizes. */
  async files(): Promise<DrawingFile[]> {
    return (await this.listed()).map(({ file, modified, size }) => ({ file, modified, size }));
  }

  /** The bytes of the Drawing file, `undefined` if there is none. */
  async read(file: string): Promise<Uint8Array | undefined> {
    return nameOf(file) ? this.storage.read(`${drawings}/${file}`) : undefined;
  }

  /** Writes the Drawing file whole if it holds `expected` (none: if there is no such file); whether it did. Not a change by the user. */
  writeIfHolding(file: string, bytes: Uint8Array, expected?: Uint8Array): Promise<boolean> {
    return this.exclusively(async () => {
      if (!(await this.holds(file, expected))) return false;
      const name = nameOf(file);
      // Left by a Drawing of that name that went without the store knowing.
      if (!expected) await this.storage.remove(cacheFolder(name));
      await this.storage.write(`${drawings}/${file}`, bytes);
      return true;
    });
  }

  /** Renames the Drawing file if it holds `expected` and nothing has the new name; whether it did. */
  renameIfHolding(from: string, to: string, expected: Uint8Array): Promise<boolean> {
    return this.exclusively(async () => {
      if (!nameOf(to) || !(await this.holds(from, expected))) return false;
      if (await this.storage.file(`${drawings}/${to}`)) return false;
      const was = (await this.storage.file(`${drawings}/${from}`))?.modified;
      const { modified } = await this.storage.write(`${drawings}/${to}`, expected);
      await this.storage.remove(`${drawings}/${from}`);
      await this.moveCaches({ name: nameOf(from), modified: was }, { name: nameOf(to), modified });
      return true;
    });
  }

  /** Deletes the Drawing file and its caches if it holds `expected`; whether it did. */
  deleteIfHolding(file: string, expected: Uint8Array): Promise<boolean> {
    return this.exclusively(async () => {
      if (!(await this.holds(file, expected))) return false;
      await this.storage.remove(`${drawings}/${file}`);
      await this.storage.remove(cacheFolder(nameOf(file)));
      return true;
    });
  }

  private async holds(file: string, expected: Uint8Array | undefined): Promise<boolean> {
    return nameOf(file) !== "" && holds(this.storage, `${drawings}/${file}`, expected);
  }

  private async write(contents: Uint8Array, name: string): Promise<FileStamp> {
    const stamp = await this.storage.write(path(name), contents);
    this.onSave?.();
    return stamp;
  }

  /** Runs `work` after everything before it, whether that worked or not. */
  private exclusively<T>(work: () => Promise<T>): Promise<T> {
    const run = this.tail.then(work, work);
    this.tail = run.catch(() => {});
    return run;
  }

  /**
   * Removes the caches of Drawings that are gone without the store's knowing.
   * Only frees space: a Drawing made under such a name later never picks up
   * its caches anyway.
   */
  async removeOrphanedCaches(): Promise<void> {
    const names = await this.names();
    for (const folder of await this.storage.folders(caches)) {
      if (!names.has(folder)) await this.storage.remove(`${caches}/${folder}`);
    }
  }

  // Caches of what the Drawing's file holds (a thumbnail per appearance, the
  // Item ID) are named for the modification time of that file. One is current
  // exactly when that is still the Drawing's: whatever changes the file makes it stale.

  /** Caches `bytes` as the `kind` of the Drawing's file as of `modified`, in place of the one before. */
  private async saveStamped(
    name: string,
    kind: string,
    modified: number,
    extension: string,
    bytes: Uint8Array,
  ): Promise<void> {
    const folder = cacheFolder(name);
    for (const file of await this.storage.names(folder)) {
      if (stampedFile.exec(file)?.[1] === kind) await this.storage.remove(`${folder}/${file}`);
    }
    await this.storage.write(`${folder}/${kind}-${modified}${extension}`, bytes);
  }

  /**
   * The cached thumbnail (PNG) of the Drawing as it is listed in `entry`, in
   * the light or dark appearance (ADR-0010), or `undefined` if there is none
   * or the Drawing changed since it was made.
   */
  async thumbnail(entry: Entry, dark = false): Promise<Uint8Array | undefined> {
    return this.storage.read(`${cacheFolder(entry.name)}/${thumbnailName(entry, dark)}`);
  }

  /**
   * Caches `png` as the thumbnail of the Drawing as it is listed in `entry`
   * for the light or dark appearance. Not a change of the Drawing.
   */
  async saveThumbnail(png: Uint8Array, entry: Entry, dark = false): Promise<void> {
    await this.saveStamped(entry.name, thumbnailKind(dark), entry.modified, ".png", png);
  }

  // Viewport

  /**
   * The viewport (scroll and zoom) the Drawing was left at, or `undefined` if
   * none was cached or it cannot be read. It is the app's own state and not
   * part of the Drawing, so it lives in the cache and never in the file.
   */
  async viewport(name: string): Promise<Viewport | undefined> {
    if (!drawingFileName(name)) return undefined;
    const bytes = await this.storage.read(`${cacheFolder(name)}/${viewportFile}`);
    if (!bytes) return undefined;
    try {
      const { originX, originY, zoom } = JSON.parse(new TextDecoder().decode(bytes));
      return [originX, originY, zoom].every(Number.isFinite)
        ? { originX, originY, zoom }
        : undefined;
    } catch {
      return undefined;
    }
  }

  /** Caches `viewport` as the one to open the Drawing at. Not a change of the Drawing. */
  async saveViewport({ originX, originY, zoom }: Viewport, name: string): Promise<void> {
    const json = JSON.stringify({ originX, originY, zoom });
    await this.storage.write(`${cacheFolder(validated(name))}/${viewportFile}`, encode(json));
  }

  /** `wanted`, or the first of "<wanted> 2", "<wanted> 3", … no Drawing but `own` has. */
  private async freeName(wanted: string, own?: string): Promise<string> {
    const taken = await this.names();
    if (own !== undefined) taken.delete(own);
    return freeDrawingName(validated(wanted), [...taken]);
  }

  /** The Drawings with their files as listed. */
  private async listed(): Promise<(DrawingFile & { name: string })[]> {
    const files = await this.storage.files(drawings);
    const names = drawingNames(files.map(({ name }) => name));
    return files.flatMap(({ name: file, modified, size }, at) => {
      const name = names[at];
      return name === undefined ? [] : [{ file, name, modified, size }];
    });
  }

  private async names(): Promise<Set<string>> {
    const names = drawingNames(await this.storage.names(drawings));
    return new Set(names.filter((name) => name !== undefined));
  }

  /**
   * Moves the caches of the Drawing `from` to `to`, whose file is its now, each last modified as told.
   * They can be made again, so they are moved file by file. The new file has a new modification
   * time, which the current ones get as their stamp; stale ones are dropped.
   */
  private async moveCaches(
    from: { name: string; modified: number | undefined },
    to: { name: string; modified: number },
  ): Promise<void> {
    const source = cacheFolder(from.name);
    const target = cacheFolder(to.name);
    await this.storage.remove(target);
    try {
      for (const file of await this.storage.names(source)) {
        const [, kind, stamp, extension = ""] = stampedFile.exec(file) ?? [];
        if (kind && Number(stamp) !== from.modified) continue;
        const bytes = await this.storage.read(`${source}/${file}`);
        const moved = kind ? `${kind}-${to.modified}${extension}` : file;
        if (bytes) await this.storage.write(`${target}/${moved}`, bytes);
      }
    } catch {
      await this.storage.remove(target);
    }
    await this.storage.remove(source);
  }
}

const entry = (name: string, modified: number, itemId: string | undefined): Entry => ({
  itemId,
  name,
  modified,
  id: itemId ?? name,
});
const newestFirst = (a: Entry, b: Entry) =>
  b.modified - a.modified || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0);

const encode = (text: string) => new TextEncoder().encode(text);

/** The Drawing's name for its file; `""` for a file that is none's. */
const nameOf = (file: string) => drawingNames([file])[0] ?? "";

function validated(name: string): string {
  fileOf(name);
  return name;
}

/** The file of the Drawing `name`; throws `InvalidName`. */
function fileOf(name: string): string {
  const file = drawingFileName(name);
  if (file === undefined) throw new InvalidName(name);
  return file;
}

const path = (name: string) => `${drawings}/${fileOf(name)}`;
const cacheFolder = (name: string) => `${caches}/${name}`;
const thumbnailKind = (dark: boolean) => (dark ? "thumbnail-dark" : "thumbnail");
const thumbnailName = (entry: Entry, dark: boolean) =>
  `${thumbnailKind(dark)}-${entry.modified}.png`;

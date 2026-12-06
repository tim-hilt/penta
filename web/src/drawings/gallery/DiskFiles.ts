import type { Core } from "../../core/Core";
import type { FileStorage } from "../../storage/FileStorage";
import { makeWholeImageFile, readDrawing } from "../imagefile/ImageFile";
import { type DrawingStore, sameBytes } from "./DrawingStore";

/** The part of a `FileSystemFileHandle` that Disk Files use; fake it in tests. */
export interface FileHandle {
  readonly name: string;
  getFile(): Promise<{ arrayBuffer(): Promise<ArrayBuffer> }>;
  createWritable(): Promise<{
    write(data: Blob): Promise<void>;
    close(): Promise<void>;
  }>;
  queryPermission(descriptor: { mode: "readwrite" }): Promise<string>;
  requestPermission(descriptor: { mode: "readwrite" }): Promise<string>;
  isSameEntry(other: FileHandle): Promise<boolean>;
}

/** Where a Device keeps the file handles of its ties; handles can only live in IndexedDB. */
export interface HandleKeeper {
  get(itemId: string): Promise<FileHandle | undefined>;
  all(): Promise<Map<string, FileHandle>>;
  put(itemId: string, handle: FileHandle): Promise<void>;
  delete(itemId: string): Promise<void>;
}

/** What the Device knows of a Drawing's tie: the file's name, and whether the browser lets the app write it now. */
export interface DiskFileState {
  file: string;
  allowed: boolean;
}

/** What an exchange did; `tieEnded` when the Disk File is gone from disk (the tie is dropped, the Drawing kept). */
export type Exchange =
  | { kind: "none" | "exchanged" | "needsPermission" }
  | { kind: "tieEnded"; file: string };

/** A file picked to be Opened or Imported: it holds no Drawing. */
export class NotADrawing extends Error {
  constructor(readonly file: string) {
    super(`“${file}” has no Drawing in it`);
  }
}

/** Draws the picture of a Drawing's bytes as PNG (light, 2x, on white paper); `undefined` if there is nothing to draw. A port, so that tests need no GPU. */
export interface DrawingPictures {
  paint(drawing: Uint8Array): Promise<Uint8Array | undefined>;
}

const lastExchangedFolder = "DiskFiles";

/**
 * The Disk Files of this Device (ADR-0040): `.excalidraw` files and Image Files
 * outside the app that Drawings are kept in step with. A tie is Device state, never
 * Synced: the file handle (in a `HandleKeeper`) and the bytes at the last
 * exchange (a file in `FileStorage`, outside the Drawings folder), both by
 * the Drawing's Item ID. The core decides every exchange; this does the I/O.
 *
 * Nothing here throws at the Drawing's expense: an exchange that cannot be
 * done (no permission, the file unreadable) leaves both sides as they are
 * and is tried again at the next one.
 */
export class DiskFiles {
  constructor(
    private readonly store: DrawingStore,
    private readonly core: Core,
    private readonly storage: FileStorage,
    private readonly handles: HandleKeeper,
    private readonly pictures: DrawingPictures,
  ) {}

  /**
   * Makes `file` a Drawing tied to it, named after it (distinct if taken), and
   * returns its name. A file with the Item ID of a Drawing in the Gallery is
   * that Drawing's: it opens it, and ties it unless it is tied already (the
   * file found its Drawing again, e.g. one Synced from another Device).
   * Throws `NotADrawing`.
   */
  async open(file: FileHandle): Promise<string> {
    const { itemId, bytes } = await this.asDrawing(await read(file), file.name);
    const known = (await this.store.list()).find((entry) => entry.itemId === itemId);
    if (known && (await this.handles.get(itemId))) return known.name;
    const name = known?.name ?? (await this.store.add(bytes, baseName(file.name)));
    await this.tie(itemId, file);
    return name;
  }

  /** Makes a Drawing of a copy of the file, named after it (distinct if taken), not tied to it, and returns its name; it gets a fresh Item ID if a Drawing of the Gallery has the file's. Throws `NotADrawing`. */
  async import(file: { name: string; bytes: Uint8Array }): Promise<string> {
    const { itemId, bytes } = await this.asDrawing(file.bytes, file.name);
    const taken = (await this.store.list()).some((entry) => entry.itemId === itemId);
    const owned = taken ? this.core.drawingWithItemId(bytes, this.core.newItemId()) : bytes;
    return this.store.add(owned, baseName(file.name));
  }

  /**
   * Writes the Drawing `name` to `file`, ties it to that file instead of any
   * other, and names it after the file (distinct if taken); returns the name.
   * The file it was tied to stays as it is. If `file` is another Drawing's
   * Disk File, that Drawing's tie ends. Nothing changes if the write fails.
   */
  async saveAs(name: string, file: FileHandle): Promise<string> {
    const app = await this.store.open(name);
    const itemId = this.core.drawingItemId(app);
    if (!itemId) throw new Error(`“${name}” has no Item ID`);
    await write(file, await this.content(file.name, app));
    for (const [otherId, other] of await this.handles.all()) {
      if (otherId !== itemId && (await other.isSameEntry(file))) await this.endTie(otherId);
    }
    await this.tie(itemId, file, app);
    return this.store.renameDistinct(name, baseName(file.name));
  }

  /** Ties the Drawing `itemId` to `file`, both holding `last` if given; without it the first exchange merges as without a base. */
  private async tie(itemId: string, file: FileHandle, last?: Uint8Array): Promise<void> {
    await this.handles.put(itemId, file);
    if (last) await this.storage.write(lastExchangedPath(itemId), last);
    else await this.storage.remove(lastExchangedPath(itemId));
  }

  private async endTie(itemId: string): Promise<void> {
    await this.handles.delete(itemId);
    await this.storage.remove(lastExchangedPath(itemId));
  }

  /** Ends the tie of the Drawing `name`, if it has one; the Disk File and the Drawing stay as they are. */
  async stopSaving(name: string): Promise<void> {
    const tie = await this.tieOf(name);
    if (tie) await this.endTie(tie.itemId);
  }

  /** The Disk File of the Drawing `name`, if it has one on this Device. */
  async state(name: string): Promise<DiskFileState | undefined> {
    try {
      const tie = await this.tieOf(name);
      return tie && { file: tie.handle.name, allowed: await isAllowed(tie.handle) };
    } catch {
      return undefined;
    }
  }

  /** The names of the Disk Files of this Device, by the Item ID of their Drawing. */
  async fileNames(): Promise<Map<string, string>> {
    try {
      const all = await this.handles.all();
      return new Map([...all].map(([itemId, handle]) => [itemId, handle.name]));
    } catch {
      return new Map();
    }
  }

  /** Drops the ties of Drawings that are gone (deleted here or by Sync); their Disk Files stay as they are. */
  async forget(itemIds: Iterable<string>): Promise<void> {
    for (const itemId of itemIds) await this.endTie(itemId).catch(() => {});
  }

  /**
   * Asks the browser for permission to write the Drawing's Disk File (call it
   * from a click); the next exchange writes what was changed meanwhile.
   */
  async allow(name: string): Promise<void> {
    try {
      await (await this.tieOf(name))?.handle.requestPermission({ mode: "readwrite" });
    } catch {
      // Not allowed: the next exchange says so.
    }
  }

  /**
   * Brings the Drawing `name` and its Disk File to the same state, merged per
   * Element, if it has one and the browser lets the app at it. Only a side
   * that differs is written; the Drawing's file is written as a change of the
   * app. A Disk File gone from disk ends the tie. Callers take the result in
   * from the store.
   */
  async exchange(name: string): Promise<Exchange> {
    try {
      const tie = await this.tieOf(name);
      if (!tie) return { kind: "none" };
      const { itemId, handle } = tie;
      if (!(await isAllowed(handle))) return { kind: "needsPermission" };
      const raw = await readIfThere(handle);
      // A file that holds no Drawing goes to the core as it is, which leaves it alone.
      const disk = raw && ((await readDrawing(this.core, raw)) ?? raw);
      const last = await this.storage.read(lastExchangedPath(itemId));
      let kept: Uint8Array | undefined;
      let toWrite: Uint8Array | undefined;
      let ended = false;
      await this.store.update(name, (app) => {
        if (!app) return app;
        const result = this.core.exchangeWithDiskFile(app, disk, last);
        ended = result.kind === "tieEnded";
        if (result.kind !== "exchanged") return app;
        kept = result.lastExchanged;
        toWrite = result.disk;
        return result.app ?? app;
      });
      if (ended) {
        await this.endTie(itemId);
        return { kind: "tieEnded", file: handle.name };
      }
      if (!kept) return { kind: "none" };
      if (toWrite) await write(handle, await this.content(handle.name, toWrite));
      if (!last || !sameBytes(last, kept))
        await this.storage.write(lastExchangedPath(itemId), kept);
      return { kind: "exchanged" };
    } catch {
      // Tried again at the next exchange.
      return { kind: "none" };
    }
  }

  /** What a Disk File called `file` holds for `drawing`: an Image File if its name ends in `.png`, else the `.excalidraw` JSON as it is. */
  private async content(file: string, drawing: Uint8Array): Promise<Uint8Array> {
    if (!hasSuffix(file, ".png")) return drawing;
    return makeWholeImageFile(this.core, { paint: () => this.pictures.paint(drawing) }, drawing);
  }

  private async tieOf(name: string): Promise<{ itemId: string; handle: FileHandle } | undefined> {
    const itemId = this.core.drawingItemId(await this.store.open(name));
    const handle = itemId ? await this.handles.get(itemId) : undefined;
    return itemId && handle ? { itemId, handle } : undefined;
  }

  /** The Drawing in the file `bytes` with its Item ID, a new one if it has none; throws `NotADrawing` if it is none. */
  private async asDrawing(
    file: Uint8Array,
    name: string,
  ): Promise<{ itemId: string; bytes: Uint8Array }> {
    const bytes = await readDrawing(this.core, file);
    if (!bytes) throw new NotADrawing(name);
    try {
      const itemId = this.core.drawingItemId(bytes) ?? this.core.newItemId();
      return { itemId, bytes: this.core.drawingWithItemId(bytes, itemId) };
    } catch {
      throw new NotADrawing(name);
    }
  }
}

const hasSuffix = (file: string, suffix: string) => file.toLowerCase().endsWith(suffix);
const suffixes = [".excalidraw.png", ".excalidraw", ".png"];
/** The Drawing's name for `file`: without the suffix of a Drawing file, in any case. */
const baseName = (file: string) => {
  const suffix = suffixes.find((s) => hasSuffix(file, s));
  return suffix ? file.slice(0, -suffix.length) : file;
};
const lastExchangedPath = (itemId: string) => `${lastExchangedFolder}/${itemId}`;

async function read(handle: FileHandle): Promise<Uint8Array> {
  return new Uint8Array(await (await handle.getFile()).arrayBuffer());
}

/** The file's bytes, `undefined` if the file is gone. */
async function readIfThere(handle: FileHandle): Promise<Uint8Array | undefined> {
  try {
    return await read(handle);
  } catch (error) {
    if (error instanceof DOMException && error.name === "NotFoundError") return undefined;
    throw error;
  }
}

async function isAllowed(handle: FileHandle): Promise<boolean> {
  return (await handle.queryPermission({ mode: "readwrite" })) === "granted";
}

/** Writes `bytes` to the file `handle` whole. */
export async function write(
  handle: Pick<FileHandle, "createWritable">,
  bytes: Uint8Array,
): Promise<void> {
  const writable = await handle.createWritable();
  await writable.write(new Blob([bytes as Uint8Array<ArrayBuffer>]));
  await writable.close();
}

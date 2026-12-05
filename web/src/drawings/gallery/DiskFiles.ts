import type { Core } from "../../core/Core";
import type { FileStorage } from "../../storage/FileStorage";
import { type DrawingStore, sameBytes } from "./DrawingStore";

/** The part of a `FileSystemFileHandle` that Disk Files use; fake it in tests. */
export interface FileHandle {
  readonly name: string;
  getFile(): Promise<{ arrayBuffer(): Promise<ArrayBuffer> }>;
  createWritable(): Promise<{ write(data: Blob): Promise<void>; close(): Promise<void> }>;
  queryPermission(descriptor: { mode: "readwrite" }): Promise<string>;
  isSameEntry(other: FileHandle): Promise<boolean>;
}

/** Where a Device keeps the file handles of its ties; handles can only live in IndexedDB. */
export interface HandleKeeper {
  get(itemId: string): Promise<FileHandle | undefined>;
  put(itemId: string, handle: FileHandle): Promise<void>;
  delete(itemId: string): Promise<void>;
}

/** A file picked to be Opened or Imported: it is no Drawing. */
export class NotADrawing extends Error {
  constructor(readonly file: string) {
    super(`“${file}” is not a Drawing`);
  }
}

const lastExchangedFolder = "DiskFiles";
const fileExtension = ".excalidraw";

/**
 * The Disk Files of this Device (ADR-0040): `.excalidraw` files outside the
 * app that Drawings are kept in step with. A tie is Device state, never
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
  ) {}

  /** Makes `file` a Drawing tied to it, named after it (distinct if taken), and returns its name; if the file is a Drawing's Disk File already, that Drawing's name. Throws `NotADrawing`. */
  async open(file: FileHandle): Promise<string> {
    const bytes = await read(file);
    const itemId = this.itemIdOf(bytes, file.name);
    const known = (await this.store.list()).find((entry) => entry.itemId === itemId);
    if (known && (await this.handles.get(itemId))) return known.name;
    const owned = await this.ownId(bytes, itemId);
    const name = await this.store.add(owned, baseName(file.name));
    await this.handles.put(this.core.drawingItemId(owned)!, file);
    return name;
  }

  /** Makes a Drawing of a copy of the file, named after it (distinct if taken), not tied to it, and returns its name. Throws `NotADrawing`. */
  async import(file: { name: string; bytes: Uint8Array }): Promise<string> {
    const itemId = this.itemIdOf(file.bytes, file.name);
    return this.store.add(await this.ownId(file.bytes, itemId), baseName(file.name));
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
    for (const { itemId: otherId } of await this.store.list()) {
      const other = otherId && otherId !== itemId ? await this.handles.get(otherId) : undefined;
      if (other && (await other.isSameEntry(file))) await this.endTie(otherId!);
    }
    await write(file, app);
    await this.handles.put(itemId, file);
    await this.storage.write(lastExchangedPath(itemId), app);
    return this.store.renameDistinct(name, baseName(file.name));
  }

  private async endTie(itemId: string): Promise<void> {
    await this.handles.delete(itemId);
    await this.storage.remove(lastExchangedPath(itemId));
  }

  /**
   * Brings the Drawing `name` and its Disk File to the same state, merged per
   * Element, if it has one and the browser lets the app at it. Only a side
   * that differs is written; the Drawing's file is written as a change of the
   * app. Callers take the result in from the store.
   */
  async exchange(name: string): Promise<void> {
    try {
      const itemId = this.core.drawingItemId(await this.store.open(name));
      const handle = itemId && (await this.handles.get(itemId));
      if (!itemId || !handle || (await handle.queryPermission({ mode: "readwrite" })) !== "granted")
        return;
      const disk = await readIfThere(handle);
      const last = await this.storage.read(lastExchangedPath(itemId));
      let kept: Uint8Array | undefined;
      let toWrite: Uint8Array | undefined;
      await this.store.update(name, (app) => {
        if (!app) return app;
        const result = this.core.exchangeWithDiskFile(app, disk, last);
        if (result.kind !== "exchanged") return app;
        kept = result.lastExchanged;
        toWrite = result.disk;
        return result.app ?? app;
      });
      if (!kept) return;
      if (toWrite) await write(handle, toWrite);
      if (!last || !sameBytes(last, kept))
        await this.storage.write(lastExchangedPath(itemId), kept);
    } catch {
      // Tried again at the next exchange.
    }
  }

  /** The Item ID of the Drawing `bytes`, or a new one if it has none; throws `NotADrawing` if it is none. */
  private itemIdOf(bytes: Uint8Array, file: string): string {
    try {
      const id = this.core.drawingItemId(bytes) ?? this.core.newItemId();
      this.core.drawingWithItemId(bytes, id);
      return id;
    } catch {
      throw new NotADrawing(file);
    }
  }

  /** `bytes` as a Drawing with `itemId`, or with a new Item ID if a Drawing of the Gallery has it. */
  private async ownId(bytes: Uint8Array, itemId: string): Promise<Uint8Array> {
    const taken = (await this.store.list()).some((entry) => entry.itemId === itemId);
    return this.core.drawingWithItemId(bytes, taken ? this.core.newItemId() : itemId);
  }
}

const baseName = (file: string) =>
  file.endsWith(fileExtension) ? file.slice(0, -fileExtension.length) : file;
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

async function write(handle: FileHandle, bytes: Uint8Array): Promise<void> {
  const writable = await handle.createWritable();
  await writable.write(new Blob([bytes as Uint8Array<ArrayBuffer>]));
  await writable.close();
}

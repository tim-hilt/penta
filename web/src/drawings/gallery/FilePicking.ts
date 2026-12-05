import type { FileHandle, HandleKeeper } from "./DiskFiles";
import type { Gallery } from "./Gallery";

/** What the Gallery asks of the browser to bring a file in. Each resolves `undefined` if the user cancelled. */
export interface FilePicking {
  /** Whether Open… can be offered: only where the browser lets the app keep the file (File System Access). */
  readonly canOpen: boolean;
  /** Whether Save As… can be offered: with the same condition as Open…. */
  readonly canSaveAs: boolean;
  open(): Promise<FileHandle | undefined>;
  /** The file the user chose to save a Drawing called `name` to, starting in Downloads. */
  saveAs(name: string): Promise<FileHandle | undefined>;
  import(): Promise<{ name: string; bytes: Uint8Array } | undefined>;
}

type OpenFilePicker = (options: {
  /** Asks for write access with the pick, which a tie needs. */
  mode: "readwrite";
  types: { description: string; accept: Record<string, string[]> }[];
}) => Promise<FileHandle[]>;

type SaveFilePicker = (options: {
  suggestedName: string;
  startIn: string;
  types: typeof excalidrawTypes;
}) => Promise<FileHandle>;

const excalidrawType = {
  description: "Excalidraw",
  accept: { "application/vnd.excalidraw+json": [".excalidraw"] },
};

const excalidrawTypes = [excalidrawType];

const cancelled = (error: unknown) => error instanceof DOMException && error.name === "AbortError";

/** The browser's pickers: Chromium's file picker for Open…, a file input for Import… everywhere. */
export const browserFilePicking: FilePicking = {
  get canOpen() {
    return "showOpenFilePicker" in globalThis;
  },

  get canSaveAs() {
    return "showSaveFilePicker" in globalThis;
  },

  async saveAs(name) {
    const pick = (globalThis as { showSaveFilePicker?: SaveFilePicker }).showSaveFilePicker;
    try {
      return await pick!.call(globalThis, {
        suggestedName: `${name}.excalidraw`,
        startIn: "downloads",
        types: excalidrawTypes,
      });
    } catch (error) {
      if (cancelled(error)) return undefined;
      throw error;
    }
  },

  async open() {
    const pick = (globalThis as { showOpenFilePicker?: OpenFilePicker }).showOpenFilePicker;
    try {
      return (await pick!.call(globalThis, { mode: "readwrite", types: [excalidrawType] }))[0];
    } catch (error) {
      if (cancelled(error)) return undefined;
      throw error;
    }
  },

  async import() {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = ".excalidraw,application/vnd.excalidraw+json,application/json";
    const file = await new Promise<File | undefined>((resolve) => {
      input.addEventListener("change", () => resolve(input.files?.[0]), { once: true });
      input.addEventListener("cancel", () => resolve(undefined), { once: true });
      input.click();
    });
    return file && { name: file.name, bytes: new Uint8Array(await file.arrayBuffer()) };
  },
};

const database = "pkm-disk-files";
const handles = "handles";

/**
 * The file handles of the ties in IndexedDB, the only place a browser keeps
 * them (ADR-0040). Local to this browser and never Synced.
 */
export class IndexedDbHandles implements HandleKeeper {
  private opened: Promise<IDBDatabase> | undefined;

  private db(): Promise<IDBDatabase> {
    this.opened ??= new Promise((resolve, reject) => {
      const request = indexedDB.open(database, 1);
      request.onupgradeneeded = () => request.result.createObjectStore(handles);
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    return this.opened;
  }

  private async run<T>(mode: IDBTransactionMode, work: (store: IDBObjectStore) => IDBRequest<T>) {
    const db = await this.db();
    return new Promise<T>((resolve, reject) => {
      const request = work(db.transaction(handles, mode).objectStore(handles));
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
  }

  get(itemId: string): Promise<FileHandle | undefined> {
    return this.run("readonly", (store) => store.get(itemId));
  }

  async all(): Promise<Map<string, FileHandle>> {
    const keys = await this.run("readonly", (store) => store.getAllKeys());
    const values = await this.run("readonly", (store) => store.getAll());
    return new Map(keys.map((key, i) => [key as string, values[i] as FileHandle]));
  }

  async put(itemId: string, handle: FileHandle): Promise<void> {
    await this.run("readwrite", (store) => store.put(handle, itemId));
  }

  async delete(itemId: string): Promise<void> {
    await this.run("readwrite", (store) => store.delete(itemId));
  }
}

/** Lets the user pick a file and Opens it in the Gallery. */
export async function openPicked(gallery: Gallery, files: FilePicking): Promise<void> {
  const handle = await files.open().catch(() => undefined);
  if (handle) await gallery.openFile(handle);
}

/** Lets the user choose a file for the open Drawing and Saves it As that. */
export async function saveAsPicked(gallery: Gallery, files: FilePicking): Promise<void> {
  const name = gallery.open?.name;
  if (name === undefined) return;
  const handle = await files.saveAs(name).catch(() => undefined);
  if (handle) await gallery.saveOpenAs(handle);
}

/** Lets the user pick a file and Imports it into the Gallery. */
export async function importPicked(gallery: Gallery, files: FilePicking): Promise<void> {
  const file = await files.import().catch(() => undefined);
  if (file) await gallery.importFile(file);
}

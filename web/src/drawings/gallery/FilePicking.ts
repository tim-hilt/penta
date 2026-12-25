import { imageFileName } from "../../core/Core";
import type { FileHandle, HandleKeeper } from "./DiskFiles";
import type { Gallery } from "./Gallery";

/** What the Gallery asks of the browser to bring a file in. Each resolves `undefined` if the user cancelled. */
export interface FilePicking {
  /** Whether Open… can be offered: only where the browser lets the app keep the file (File System Access). */
  readonly canOpen: boolean;
  /** Whether Save As… can be offered: with the same condition as Open…. */
  readonly canSaveAs: boolean;
  open(): Promise<FileHandle | undefined>;
  /** The file the user chose to save to, starting in Downloads with `fileName` filled in. */
  saveAs(fileName: string): Promise<FileHandle | undefined>;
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
  types: { description: string; accept: Record<string, string[]> }[];
}) => Promise<FileHandle>;

const excalidrawType = {
  description: "Excalidraw",
  accept: { "application/vnd.excalidraw+json": [".excalidraw"] },
};

/** Chromium takes single extensions only, so `.excalidraw.png` is matched by `.png` (which keeps an existing one from being greyed out). */
const imageFileType = { description: "Image File", accept: { "image/png": [".png"] } };

/** What Save As… and Save a Copy… offer: they write Image Files only (ADR-0041). */
const saveTypes = [imageFileType];

const openType = {
  description: "Excalidraw or Image File",
  accept: { ...excalidrawType.accept, ...imageFileType.accept },
};

const cancelled = (error: unknown) => error instanceof DOMException && error.name === "AbortError";

/** The browser's pickers: Chromium's file pickers for Open… and Save As…, a file input for Import… everywhere. */
export const browserFilePicking: FilePicking = {
  get canOpen() {
    return "showOpenFilePicker" in globalThis;
  },

  get canSaveAs() {
    return "showSaveFilePicker" in globalThis;
  },

  async saveAs(fileName) {
    const pick = (globalThis as { showSaveFilePicker?: SaveFilePicker }).showSaveFilePicker;
    try {
      return await pick!.call(globalThis, {
        suggestedName: fileName,
        startIn: "downloads",
        types: saveTypes,
      });
    } catch (error) {
      if (cancelled(error)) return undefined;
      throw error;
    }
  },

  async open() {
    const pick = (globalThis as { showOpenFilePicker?: OpenFilePicker }).showOpenFilePicker;
    try {
      return (await pick!.call(globalThis, { mode: "readwrite", types: [openType] }))[0];
    } catch (error) {
      if (cancelled(error)) return undefined;
      throw error;
    }
  },

  async import() {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = ".excalidraw,.png,image/png,application/vnd.excalidraw+json,application/json";
    const file = await new Promise<File | undefined>((resolve) => {
      input.addEventListener("change", () => resolve(input.files?.[0]), {
        once: true,
      });
      input.addEventListener("cancel", () => resolve(undefined), {
        once: true,
      });
      input.click();
    });
    return (
      file && {
        name: file.name,
        bytes: new Uint8Array(await file.arrayBuffer()),
      }
    );
  },
};

const database = "penta-disk-files";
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

  private async objects(mode: IDBTransactionMode): Promise<IDBObjectStore> {
    return (await this.db()).transaction(handles, mode).objectStore(handles);
  }

  async get(itemId: string): Promise<FileHandle | undefined> {
    return done((await this.objects("readonly")).get(itemId));
  }

  async all(): Promise<Map<string, FileHandle>> {
    // One transaction, so that keys and values match.
    const objects = await this.objects("readonly");
    const [keys, values] = await Promise.all([done(objects.getAllKeys()), done(objects.getAll())]);
    return new Map(keys.map((key, i) => [key as string, values[i] as FileHandle]));
  }

  async put(itemId: string, handle: FileHandle): Promise<void> {
    await done((await this.objects("readwrite")).put(handle, itemId));
  }

  async delete(itemId: string): Promise<void> {
    await done((await this.objects("readwrite")).delete(itemId));
  }
}

const done = <T>(request: IDBRequest<T>) =>
  new Promise<T>((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });

/** Lets the user pick a file and Opens it in the Gallery. */
export async function openPicked(gallery: Gallery, files: FilePicking): Promise<void> {
  const handle = await files.open().catch(() => undefined);
  if (handle) await gallery.openFile(handle);
}

/** Lets the user choose a file for the open Drawing and Saves it As that. */
export async function saveAsPicked(gallery: Gallery, files: FilePicking): Promise<void> {
  const name = gallery.open?.name;
  if (name === undefined) return;
  const handle = await files.saveAs(imageFileName(name)).catch(() => undefined);
  if (handle) await gallery.saveOpenAs(handle);
}

/** Lets the user pick a file and Imports it into the Gallery. */
export async function importPicked(gallery: Gallery, files: FilePicking): Promise<void> {
  const file = await files.import().catch(() => undefined);
  if (file) await gallery.importFile(file);
}

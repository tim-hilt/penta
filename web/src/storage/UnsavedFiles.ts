import type { FileStorage } from "./FileStorage";

/** What a store is opened on. */
export interface SavedFiles {
  /** The names of the files directly in `folder`. */
  names(folder: string): Promise<string[]>;
  read(path: string): Promise<Uint8Array | undefined>;
}

interface Change {
  /** `undefined`: the file is to be removed. */
  bytes: Uint8Array | undefined;
  /** Who writes it. */
  owner: object;
}

/**
 * The changes still to be written to a storage, one per file, until they are: a write that failed
 * stays. Reading shows them as written, so a store opened meanwhile does not lose them. Shared by
 * all users of a storage, as they share files (the Tags): a later change of a file replaces the
 * one waiting, whoever made it.
 */
export class UnsavedFiles implements SavedFiles {
  private static readonly all = new WeakMap<FileStorage, UnsavedFiles>();

  static of(storage: FileStorage): UnsavedFiles {
    let files = UnsavedFiles.all.get(storage);
    if (!files) UnsavedFiles.all.set(storage, (files = new UnsavedFiles(storage)));
    return files;
  }

  private readonly changes = new Map<string, Change>();
  /** The writes in progress: each waits for the one before. */
  private writing: Promise<void> = Promise.resolve();

  private constructor(private readonly storage: FileStorage) {}

  get settled(): Promise<void> {
    return this.writing;
  }

  put(owner: object, path: string, bytes: Uint8Array | undefined): void {
    // At the end: files are written in the order they were last changed.
    this.changes.delete(path);
    this.changes.set(path, { bytes, owner });
  }

  has(owner: object): boolean {
    return [...this.changes.values()].some((change) => change.owner === owner);
  }

  /**
   * Writes `owner`'s changes, telling `written` of each. One that fails does not keep the others
   * from being written (a removal may make room); rejects with the first failure.
   */
  write(
    owner: object,
    written: (path: string, bytes: Uint8Array | undefined) => void,
  ): Promise<void> {
    const done = this.writing.then(async () => {
      let failure: { error: unknown } | undefined;
      for (const [path, change] of Array.from(this.changes)) {
        if (change.owner !== owner || this.changes.get(path) !== change) continue;
        try {
          if (change.bytes === undefined) await this.storage.remove(path);
          else await this.storage.write(path, change.bytes);
        } catch (error) {
          failure ??= { error };
          continue;
        }
        // Changed again while it was written: that is still to do.
        if (this.changes.get(path) === change) this.changes.delete(path);
        written(path, change.bytes);
      }
      if (failure) throw failure.error;
    });
    this.writing = done.catch(() => {});
    return done;
  }

  async read(path: string): Promise<Uint8Array | undefined> {
    const change = this.changes.get(path);
    return change ? change.bytes : this.storage.read(path);
  }

  async names(folder: string): Promise<string[]> {
    // Noted before listing: a change may be written, and forgotten, meanwhile.
    const waiting = [...this.changes];
    const names = new Set((await this.storage.files(folder)).map((file) => file.name));
    for (const [path, { bytes }] of waiting) {
      const name = path.slice(folder.length + 1);
      if (!path.startsWith(`${folder}/`) || name.includes("/")) continue;
      if (bytes === undefined) names.delete(name);
      else names.add(name);
    }
    return [...names];
  }
}

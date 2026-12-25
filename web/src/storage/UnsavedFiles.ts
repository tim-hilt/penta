import type { FileInfo, FileStamp, FileStorage, StoredFile } from "./FileStorage";

interface Change {
  /** `undefined`: the file is to be removed. */
  bytes: Uint8Array | undefined;
  /** Who writes it. */
  owner: object;
  /** Like no other change's, and no written file's. */
  stamp: FileStamp;
}

/**
 * The changes still to be written to a storage, one per file, until they are: a write that failed
 * stays. Reading shows them as written, so a store opened meanwhile does not lose them. Shared by
 * all users of a storage, as they share files (the Tags): a later change of a file replaces the
 * one waiting, whoever made it.
 */
export class UnsavedFiles {
  private static readonly all = new WeakMap<FileStorage, UnsavedFiles>();

  static of(storage: FileStorage): UnsavedFiles {
    let files = UnsavedFiles.all.get(storage);
    if (!files) UnsavedFiles.all.set(storage, (files = new UnsavedFiles(storage)));
    return files;
  }

  private readonly changes = new Map<string, Change>();
  private puts = 0;
  /** The writes in progress: each waits for the one before. */
  private writing: Promise<void> = Promise.resolve();

  private constructor(private readonly storage: FileStorage) {}

  get settled(): Promise<void> {
    return this.writing;
  }

  /** Notes the change; the stamp the file has until that is written. */
  put(owner: object, path: string, bytes: Uint8Array | undefined): FileStamp {
    const stamp = { modified: -++this.puts, size: bytes?.length ?? 0 };
    // At the end: files are written in the order they were last changed.
    this.changes.delete(path);
    this.changes.set(path, { bytes, owner, stamp });
    return stamp;
  }

  /**
   * Writes `owner`'s changes, telling `written` of each, with the stamp the file has now unless it
   * was removed or is changed again already. One that fails does not keep the others from being
   * written (a removal may make room); rejects with the first failure.
   */
  write(
    owner: object,
    written: (path: string, bytes: Uint8Array | undefined, stamp: FileStamp | undefined) => void,
  ): Promise<void> {
    const done = this.writing.then(async () => {
      let failure: { error: unknown } | undefined;
      for (const [path, change] of Array.from(this.changes)) {
        if (change.owner !== owner || this.changes.get(path) !== change) continue;
        let stamp: FileStamp | undefined;
        try {
          if (change.bytes === undefined) await this.storage.remove(path);
          else stamp = await this.storage.write(path, change.bytes);
        } catch (error) {
          failure ??= { error };
          continue;
        }
        // Changed again while it was written: that is still to do.
        if (this.changes.get(path) === change) this.changes.delete(path);
        else stamp = undefined;
        written(path, change.bytes, stamp);
      }
      if (failure) throw failure.error;
    });
    this.writing = done.catch(() => {});
    return done;
  }

  async file(path: string): Promise<StoredFile | undefined> {
    const change = this.changes.get(path);
    if (!change) return this.storage.file(path);
    const { bytes, stamp } = change;
    return bytes && { ...stamp, bytes: async () => bytes };
  }

  async read(path: string): Promise<Uint8Array | undefined> {
    return (await this.file(path))?.bytes();
  }

  /** The files directly in `folder` as of this call. */
  async files(folder: string): Promise<FileInfo[]> {
    // Noted before listing: a change may be written, and forgotten, meanwhile.
    const waiting = [...this.changes];
    const files = new Map((await this.storage.files(folder)).map((file) => [file.name, file]));
    for (const [path, { bytes, stamp }] of waiting) {
      const name = path.slice(folder.length + 1);
      if (!path.startsWith(`${folder}/`) || name.includes("/")) continue;
      if (bytes === undefined) files.delete(name);
      else files.set(name, { name, ...stamp });
    }
    return [...files.values()];
  }
}

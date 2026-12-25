import { isAttachmentFile } from "../core/Core";
import type { SavedFiles, UnsavedFiles } from "./UnsavedFiles";

/** What the core's stores have in common: they work on files in memory and tell which they changed. */
export interface ChangingStore {
  takeChanges(): string[];
  /** `undefined` for a file the store removed. */
  fileBytes(path: string): Uint8Array | undefined;
  /** Lets go of a file that is saved; not a change. */
  unloadFile(path: string): void;
  free(): void;
}

/**
 * Keeps a core store's files in storage: saves what the store changed, one write after another,
 * and tries what could not be written again with every later save.
 *
 * Attachments (pictures and Videos) are not held in memory, where they would add up: a store isn't
 * given them, and those it adds are let go once saved. `readAttachment` reads them.
 */
export abstract class StoreFiles<Store extends ChangingStore> {
  /** Called after files were written or removed, for Sync to follow. */
  onSaved: () => void = () => {};

  /** How many changes the store has made. */
  private taken = 0;

  protected constructor(
    private current: Store,
    /** The files, with what is still to be written. */
    protected readonly files: UnsavedFiles,
    /** Opens a store on the files as they are. */
    private readonly load: (files: SavedFiles) => Promise<Store>,
    /** The folder of the store's Items, with their Attachments beside them. */
    private readonly folder: string,
  ) {}

  /** The store; a new one after `reload`. */
  get store(): Store {
    return this.current;
  }

  /** Settles when the writes in progress are over. */
  get saving(): Promise<void> {
    return this.files.settled;
  }

  /**
   * Saves what the store changed, and what failed to be written before: once it resolves, nothing
   * is left to write. Rejects if a write failed; that file is then tried again by the next call.
   */
  save(): Promise<void> {
    this.take();
    const written: string[] = [];
    return this.files
      .write(this, (path, bytes) => {
        written.push(path);
        if (bytes && this.isAttachment(path)) this.store.unloadFile(path);
      })
      .finally(() => {
        if (written.length > 0) this.saved(written);
      });
  }

  /**
   * Starts over from what the files hold now, after Sync wrote or deleted some. What the store
   * changed is saved first; the old store is freed.
   */
  async reload(): Promise<void> {
    for (;;) {
      this.beforeReload(this.current);
      // What can't be written now is read back from what is still to be written.
      await this.save().catch(() => {});
      const taken = this.taken;
      const reloaded = await this.load(this.files);
      // What the store changed while the files were read may be missing from them.
      this.beforeReload(this.current);
      this.take();
      if (this.taken === taken) {
        this.current.free();
        this.current = reloaded;
        return;
      }
      reloaded.free();
    }
  }

  /** Makes the store's pending changes, which can't outlive it. */
  protected beforeReload(_store: Store): void {}

  /** The bytes of the Attachment `name` beside the Items; `undefined` if there is none. */
  async readAttachment(name: string): Promise<Uint8Array | undefined> {
    if (!isAttachmentFile(name)) return undefined;
    const path = `${this.folder}/${name}`;
    // Just added, perhaps not saved yet.
    return this.store.fileBytes(path) ?? this.files.read(path);
  }

  private isAttachment(path: string): boolean {
    const name = path.slice(this.folder.length + 1);
    return path.startsWith(`${this.folder}/`) && isAttachmentFile(name);
  }

  /** A save wrote or removed `paths`. */
  protected saved(_paths: string[]): void {
    this.onSaved();
  }

  /** What the files hold now is noted at once, so that a later change can't overtake this save. */
  private take(): void {
    for (const path of this.current.takeChanges()) {
      this.files.put(this, path, this.current.fileBytes(path));
      this.taken++;
    }
  }
}

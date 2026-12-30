import { isAttachmentFile } from "../core/Core";
import { type FileInfo, type FileStamp, type FileStorage, sameStamp, stampOf } from "./FileStorage";
import { inParallel } from "./inParallel";
import { UnsavedFiles } from "./UnsavedFiles";

/** What the core's stores have in common: they work on files in memory and tell which they changed. */
export interface ChangingStore {
  takeChanges(): string[];
  /** `undefined` for a file the store removed. */
  fileBytes(path: string): Uint8Array | undefined;
  /** Puts a file there as it is saved; not a change. */
  loadFile(path: string, text: string): void;
  /** Lets go of a file; not a change. */
  unloadFile(path: string): void;
}

/** A kind of store: which files it works on, and how to make one without any. */
export interface StoreKind<Store extends ChangingStore> {
  create(): Store;
  /** The files to load, by their paths, `*` standing for any name. */
  textFiles(): string[];
  /** The folder of the Items, with their Attachments beside them. */
  folder(): string;
}

/** The kind of a store class that still has its folder and files as static functions. */
export function kindOf<Store extends ChangingStore>(
  Class: (new () => Store) & { textFiles(): string[]; folder(): string },
): StoreKind<Store> {
  return {
    create: () => new Class(),
    textFiles: () => Class.textFiles(),
    folder: () => Class.folder(),
  };
}

/** How many files are read at once: more than one, as each waits on the browser. */
const readsAtOnce = 16;

/**
 * Keeps a core store's files in storage: loads them into the store, again where they were written
 * by Sync, another store or another tab (`reload`), saves what the store changed, one write after
 * another, and tries what could not be written again with every later save.
 *
 * Attachments (pictures and Videos) are not held in memory, where they would add up: a store isn't
 * given them, and those it adds are let go once saved. `readAttachment` reads them.
 */
export abstract class StoreFiles<Store extends ChangingStore> {
  /** Called after files were written or removed, for Sync to follow. */
  onSaved: () => void = () => {};

  /** The store; without the saved files until the first `reload`. */
  readonly store: Store;
  /** The files, with what is still to be written. */
  protected readonly files: UnsavedFiles;
  private readonly folder: string;
  private readonly patterns: Pattern[];
  /**
   * The stamp of each file as the store has it. Each change of a file, by the store or by loading
   * it, makes this another object, so one that is the same is of a file unchanged since.
   */
  private readonly held = new Map<string, FileStamp>();
  /** The refreshes in progress: each waits for the one before, which may have read older bytes. */
  private refreshing: Promise<void> = Promise.resolve();

  protected constructor(kind: StoreKind<Store>, storage: FileStorage) {
    this.store = kind.create();
    this.files = UnsavedFiles.of(storage);
    this.folder = kind.folder();
    this.patterns = kind.textFiles().map(pattern);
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
      .write(this, (path, bytes, stamp) => {
        written.push(path);
        if (stamp && this.held.has(path)) this.held.set(path, stamp);
        if (bytes && this.isAttachment(path)) this.store.unloadFile(path);
      })
      .finally(() => {
        if (written.length > 0) this.saved(written);
      });
  }

  /**
   * Brings the store to what the files hold now, after Sync or another tab wrote or deleted some:
   * reads those that are not as the store has them. What the store changed, before or meanwhile,
   * stays; what it changed before is saved first.
   */
  async reload(): Promise<void> {
    // What can't be written now stays among the files as still to be written.
    await this.save().catch(() => {});
    await this.refresh(() => this.outdated());
  }

  /** Loads those of the files that `find` names which are not as the store has them. */
  protected refresh(find: () => Promise<string[]>): Promise<void> {
    const done = this.refreshing.then(async () => {
      await inParallel(await find(), readsAtOnce, (path) => this.load(path));
    });
    this.refreshing = done.catch(() => {});
    return done;
  }

  /** The files written, added or deleted since the store got them. */
  private async outdated(): Promise<string[]> {
    this.take();
    const before = new Map(this.held);
    const now = new Map<string, FileInfo>();
    await Promise.all(
      this.patterns.map(async ({ folder, matches }) => {
        for (const file of await this.files.files(folder))
          if (matches(file.name)) now.set(`${folder}/${file.name}`, file);
      }),
    );
    const paths = new Set([...before.keys(), ...now.keys()]);
    return [...paths].filter((path) => !sameStamp(before.get(path), now.get(path)));
  }

  /** Gives the store the file as it is now, unless it has it or changes it meanwhile. */
  private async load(path: string): Promise<void> {
    this.take();
    const before = this.held.get(path);
    const file = await this.files.file(path);
    if (file && sameStamp(before, file)) return;
    const text = file && new TextDecoder().decode(await file.bytes());
    this.take();
    if (this.held.get(path) !== before) return;
    if (text === undefined) {
      this.store.unloadFile(path);
      this.held.delete(path);
    } else {
      this.store.loadFile(path, text);
      this.held.set(path, stampOf(file!));
    }
  }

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
    for (const path of this.store.takeChanges()) {
      const stamp = this.files.put(this, path, this.store.fileBytes(path));
      // Also of a file the store removed: loading it, under way, must find it changed.
      if (!this.isAttachment(path)) this.held.set(path, stamp);
    }
  }
}

/** The files directly in `folder` whose names it matches. */
interface Pattern {
  folder: string;
  matches(name: string): boolean;
}

/** Reads a path with one `*` in its name, or none. */
function pattern(path: string): Pattern {
  const slash = path.lastIndexOf("/");
  const name = path.slice(slash + 1);
  const [start, end] = name.split("*");
  return {
    folder: path.slice(0, slash),
    matches: (other) =>
      end === undefined ? other === name : other.startsWith(start) && other.endsWith(end),
  };
}

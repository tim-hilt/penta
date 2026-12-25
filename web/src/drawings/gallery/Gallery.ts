import type { Core } from "../../core/Core";
import { type DiskFiles, type FileHandle, NotADrawing } from "./DiskFiles";
import { DrawingStore, type Entry, InvalidName, NameTaken, NotFound } from "./DrawingStore";
import { OpenDrawing, type OpenDrawingOptions } from "./OpenDrawing";
import type { Thumbnails } from "./Thumbnails";

/**
 * The Gallery: the Drawings of a `DrawingStore` and which of them is open.
 * Opening one shows it in the Canvas; going back saves it and lists it again.
 * A port of the Swift `Gallery`: whoever shows it listens with `onChange` and
 * reads the state again.
 */
export class Gallery {
  /** The Drawings, last modified first. */
  drawings: Entry[] = [];
  /** The Drawing shown in the Canvas, or `undefined` while the Gallery is shown. */
  open: OpenDrawing | undefined;
  /** The Item ID of `open`, which stays through renames. */
  openId: string | undefined;
  /** The names of the Disk Files on this Device, by the Item ID of their Drawing. */
  diskFileNames = new Map<string, string>();
  /** What went wrong with the last attempt to change a Drawing, to tell the user. */
  failure: string | undefined;
  /** Called after any change of what the properties above hold. */
  onChange: () => void = () => {};
  /** Counts what was asked to be shown, so that only the last is. */
  private requests = 0;

  private constructor(
    private readonly store: DrawingStore,
    private readonly core: Core,
    /** The pictures of the Drawings for their cards. */
    readonly thumbnails: Thumbnails,
    private readonly options: OpenDrawingOptions,
  ) {}

  /** Lists the Drawings, after clearing out the caches of Drawings that are gone. */
  static async start(
    store: DrawingStore,
    core: Core,
    thumbnails: Thumbnails,
    options: OpenDrawingOptions = {},
  ): Promise<Gallery> {
    const gallery = new Gallery(store, core, thumbnails, options);
    await store.removeOrphanedCaches().catch(() => {});
    await gallery.reload();
    return gallery;
  }

  /** Lists the Drawings again, dropping the ties of those that are gone (deleted here or by Sync). */
  async reload(): Promise<void> {
    const diskFiles = this.options.diskFiles;
    // Read before listing: a tie made meanwhile is never taken for one of a gone Drawing.
    const tied = (await diskFiles?.fileNames()) ?? new Map<string, string>();
    try {
      this.drawings = await this.store.list();
      const listed = new Set(this.drawings.map((entry) => entry.itemId));
      const gone = [...tied.keys()].filter((itemId) => !listed.has(itemId));
      await diskFiles?.forget(gone);
      for (const itemId of gone) tied.delete(itemId);
    } catch {
      this.drawings = [];
    }
    this.diskFileNames = tied;
    this.onChange();
  }

  /** Makes a new empty Drawing, named `name` (made distinct if taken) or, if blank, by the date, and opens it. */
  createDrawing(name = ""): Promise<void> {
    return this.attempt("Could not create a Drawing.", async () => {
      const editor = this.core.makeEditor();
      const empty = editor.save();
      editor.free();
      await this.show(
        name.trim() === "" ? await this.store.create(empty) : await this.store.add(empty, name),
      );
    });
  }

  /** Makes the file a Drawing tied to it as its Disk File (the one it already is, if it is) and opens it. */
  openFile(file: FileHandle): Promise<void> {
    return this.attempt("Could not open the file.", async () => {
      await this.close();
      await this.show(await this.diskFiles.open(file));
    });
  }

  /** Writes the open Drawing to the file, ties it to it and names it after it. */
  saveOpenAs(file: FileHandle): Promise<void> {
    return this.attempt("Could not save the Drawing.", async () => {
      await this.open?.saveAs(file);
      await this.reload();
    });
  }

  /** Ends the open Drawing's tie to its Disk File; both stay. */
  stopSavingOpen(): Promise<void> {
    return this.attempt("Could not stop saving to the file.", async () => {
      await this.open?.stopSaving();
      await this.reload();
    });
  }

  /** Makes a Drawing of a copy of the file, which is not tied to it, and opens it. */
  importFile(file: { name: string; bytes: Uint8Array }): Promise<void> {
    return this.attempt("Could not import the file.", async () => {
      await this.close();
      await this.show(await this.diskFiles.import(file));
    });
  }

  private get diskFiles(): DiskFiles {
    if (!this.options.diskFiles) throw new Error("the Gallery has no Disk Files");
    return this.options.diskFiles;
  }

  /** Gives a Drawing another name; tells the user if that name is taken or cannot be used. */
  renameDrawing(name: string, newName: string): Promise<void> {
    return this.attempt(`Could not rename “${name}”.`, async () => {
      await this.store.rename(name, newName);
      await this.reload();
    });
  }

  duplicateDrawing(name: string): Promise<void> {
    return this.attempt(`Could not duplicate “${name}”.`, async () => {
      await this.store.duplicate(name);
      await this.reload();
    });
  }

  /** Deletes a Drawing for good; the caller confirms with the user first. */
  deleteDrawing(name: string): Promise<void> {
    return this.attempt(`Could not delete “${name}”.`, async () => {
      await this.store.delete(name);
      await this.reload();
    });
  }

  /** Opens the Drawing with the Item ID `id` (an `Entry.id`). */
  openDrawing(id: string): Promise<void> {
    if (id === this.openId) {
      // Also drops an open still under way.
      this.requests++;
      return Promise.resolve();
    }
    // Taken now: what is asked for while the name is looked up comes after.
    const request = ++this.requests;
    return this.attempt("Could not open the Drawing.", async () => {
      const name = await this.store.nameOf(id);
      if (name === undefined) throw new NotFound(id);
      await this.show(name, id, request);
    });
  }

  /** Saves the open Drawing and returns to the Gallery. */
  async close(): Promise<void> {
    this.requests++;
    const drawing = this.open;
    if (!drawing) return;
    this.open = undefined;
    this.openId = undefined;
    // Whoever shows the Drawing lets go of its editor before that is freed.
    this.onChange();
    await drawing.close();
    drawing.editor.free();
    await this.reload();
  }

  dismissFailure(): void {
    this.failure = undefined;
    this.onChange();
  }

  /** Opens the Drawing `name`, whose Item ID is `id` (looked up if not given), in place of the one open. */
  private async show(name: string, id?: string, request = ++this.requests): Promise<void> {
    // Saved first, as `name` may be the one open.
    await this.open?.saveNow();
    if (request !== this.requests || this.open?.name === name) return;
    const drawing = await OpenDrawing.open(name, this.store, this.core, this.options);
    // Deleted by Sync: back to the Gallery, without saving.
    drawing.onDeleted = () => {
      if (this.open !== drawing) return;
      this.open = undefined;
      this.openId = undefined;
      this.onChange();
      drawing.editor.free();
    };
    const itemId = id ?? (await this.store.list()).find((entry) => entry.name === name)?.id;
    if (request !== this.requests) return drawing.editor.free();
    const previous = this.open;
    this.openId = itemId;
    this.open = drawing;
    this.onChange();
    if (!previous) return;
    await previous.close();
    previous.editor.free();
    await this.reload();
  }

  private async attempt(message: string, work: () => Promise<void>): Promise<void> {
    this.failure = undefined;
    try {
      await work();
    } catch (error) {
      this.failure =
        error instanceof NameTaken
          ? `“${error.name}” already exists. Choose another name.`
          : error instanceof NotADrawing
            ? error.message
            : error instanceof InvalidName
              ? "That name cannot be used. Choose another name."
              : message;
      this.onChange();
    }
  }
}

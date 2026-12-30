import type { Core, Editor, Viewport } from "../../core/Core";
import { type FileStamp, type StoredFile, sameStamp, stampOf } from "../../storage/FileStorage";
import type { DiskFiles, DiskFileState, FileHandle } from "./DiskFiles";
import { type DrawingStore, NotFound } from "./DrawingStore";

export interface OpenDrawingOptions {
  /** How long after the last change the Drawing is saved; milliseconds. */
  autosaveDelay?: number;
  /** The Disk Files of the Device: a Drawing with one is exchanged with it when opened, after a save and when the page comes back to the front. */
  diskFiles?: DiskFiles;
}

const sameViewport = (a: Viewport, b: Viewport) =>
  a.originX === b.originX && a.originY === b.originY && a.zoom === b.zoom;

/**
 * A Drawing opened from the `DrawingStore` into an `Editor`, kept saved: a
 * change is saved `autosaveDelay` after the last one, and `saveNow` saves at
 * once (leaving the Drawing, the page going to the background). A port of the
 * Swift `OpenDrawing`.
 *
 * It opens at the viewport it was left at, which `saveNow` keeps in the
 * store's cache (not in the file, so panning and zooming never change the
 * Drawing); one that was never left opens at the default viewport.
 *
 * Sync (of this tab or another) changes the Drawing's file behind its back.
 * Whatever it wrote is merged into the Editor instead of reopening, live when
 * told (`syncDidChange`) and in any case before every save, so that neither
 * the user's unsaved edits nor Sync's changes are lost; a rename is followed;
 * a delete closes the Drawing (`onDeleted`), and nothing is written again: a
 * Delete wins over edits made here.
 *
 * A Drawing with a Disk File is exchanged with it after every save that wrote
 * the Drawing and when the page comes back to the front (`cameToFront`): what
 * changed in the file is merged into the Editor like what Sync wrote.
 *
 * `diskFile` tells what the Drawing's tie is now (`onDiskFileChange` says when
 * it changed). A permission the browser took back never blocks editing: the
 * Drawing is saved as usual and `allowSaving` asks again. A Disk File gone
 * from disk ends the tie; `takeLostFile` tells once which file that was.
 *
 * Writes run one after the other, so that a save never overtakes the one
 * before it or the removal of an emptied Drawing.
 */
export class OpenDrawing {
  readonly editor: Editor;
  /** Called after a Synced change reached the Editor, so that whatever shows it can show it again. */
  onMerged?: () => void;
  /** Called once when Sync deleted the Drawing: unsaved edits are dropped and nothing is saved any more. */
  onDeleted?: () => void;
  /** Called after `diskFile` changed or a tie was lost. */
  onDiskFileChange?: () => void;
  /** The Disk File of the Drawing on this Device, if it has one. */
  diskFile: DiskFileState | undefined;
  private lostFile: string | undefined;
  private currentName: string;
  private readonly delay: number;
  private readonly diskFiles: DiskFiles | undefined;
  /** The `Editor.revision` of what the file holds. */
  private savedRevision: number;
  /** The file's stamp as last read or written here; a file with another one was changed by Sync or the store. */
  private stamp: FileStamp;
  /** The viewport the cache holds, or the default if it holds none. */
  private savedViewport: Viewport;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private writes: Promise<void> = Promise.resolve();
  private closed = false;
  private deleted = false;

  /**
   * Opens `name`. Throws if the Drawing cannot be read or is not a valid
   * Drawing; it is never overwritten then.
   */
  static async open(
    name: string,
    store: DrawingStore,
    core: Core,
    options: OpenDrawingOptions = {},
  ): Promise<OpenDrawing> {
    const exchange = await options.diskFiles?.exchange(name);
    const file = await store.file(name);
    if (!file) throw new NotFound(name);
    const editor = core.makeEditor();
    try {
      editor.load(await file.bytes());
      const viewport = await store.viewport(name);
      if (viewport) editor.setViewport(viewport);
    } catch (error) {
      editor.free();
      throw error;
    }
    const drawing = new OpenDrawing(name, stampOf(file), store, core, editor, options);
    drawing.diskFile = await options.diskFiles?.state(name);
    if (exchange?.kind === "tieEnded") drawing.lostFile = exchange.file;
    return drawing;
  }

  private constructor(
    name: string,
    stamp: FileStamp,
    private readonly store: DrawingStore,
    private readonly core: Core,
    editor: Editor,
    { autosaveDelay = 1000, diskFiles }: OpenDrawingOptions,
  ) {
    this.diskFiles = diskFiles;
    this.currentName = name;
    this.stamp = stamp;
    this.editor = editor;
    this.delay = autosaveDelay;
    this.savedRevision = editor.revision();
    this.savedViewport = editor.viewport();
  }

  /** The Drawing's name; it follows a rename by Sync. */
  get name(): string {
    return this.currentName;
  }

  /** Call after input or a command reached the editor. Cheap when the Scene did not change (panning, zooming). */
  editorDidChange(): void {
    if (this.closed || this.deleted || !this.hasUnsavedChanges) return;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.saveNow(), this.delay);
  }

  /** Saves unsaved changes and the viewport now and drops the delayed save. */
  saveNow(): Promise<void> {
    this.stopTimer();
    return this.closed || this.deleted
      ? this.writes
      : this.enqueue(this.saveViewport(), () => this.saveScene());
  }

  /**
   * Sync wrote or deleted the files of the Drawings `names` (a rename as the
   * old and the new name). Takes in what Sync did to this Drawing: the changed
   * file is merged into the Editor (no undo step; Selection, Text view and
   * viewport stay), a rename is followed, a delete ends the Drawing (`onDeleted`).
   * Runs after the saves asked for before.
   */
  syncDidChange(names: string[]): Promise<void> {
    if (this.closed || this.deleted) return this.writes;
    return this.enqueue(() => this.followSync(names));
  }

  /** The page is in front again: takes in what changed in the Disk File meanwhile, and writes what it lacks. Runs after the saves asked for before. */
  cameToFront(): Promise<void> {
    if (this.closed || this.deleted || !this.diskFiles) return this.writes;
    return this.enqueue(() => this.exchangeWithDisk());
  }

  /** Asks the browser again for permission to write the Disk File (call it from a click); what was changed meanwhile is written then. Runs after the saves asked for before. */
  allowSaving(): Promise<void> {
    if (this.closed || this.deleted || !this.diskFiles) return this.writes;
    // Asked at once: the browser asks only while the click is recent.
    const asked = this.diskFiles.allow(this.name);
    return this.enqueue(async () => {
      await asked;
      await this.exchangeWithDisk();
    });
  }

  /** Ends the tie to the Disk File, which stays as it is, like the Drawing. Runs after the saves asked for before. */
  stopSaving(): Promise<void> {
    if (this.closed || this.deleted || !this.diskFiles) return this.writes;
    const diskFiles = this.diskFiles;
    return this.enqueue(async () => {
      await diskFiles.stopSaving(this.name);
      await this.showDiskFile();
    });
  }

  /** The name of the Disk File that went missing since this was last asked, once. */
  takeLostFile(): string | undefined {
    const file = this.lostFile;
    this.lostFile = undefined;
    return file;
  }

  /** Writes the Drawing to `file`, which it is tied to from then on, and takes its name; runs after the saves asked for before. */
  saveAs(file: FileHandle): Promise<void> {
    if (this.closed || this.deleted || !this.diskFiles) return this.writes;
    const diskFiles = this.diskFiles;
    return this.enqueue(async () => {
      await this.saveScene();
      this.currentName = await diskFiles.saveAs(this.name, file);
      await this.showDiskFile();
    });
  }

  private async followSync(names: string[]): Promise<void> {
    if (this.closed || this.deleted || !names.includes(this.name)) return;
    let file = await this.store.file(this.name);
    if (!file) {
      // Renamed if exactly one of the other files Sync wrote is this Drawing; otherwise a Delete won.
      const renamed = await this.renamedTo(names);
      if (!renamed) {
        this.deleted = true;
        this.stopTimer();
        this.onDeleted?.();
        return;
      }
      this.currentName = renamed.name;
      file = renamed.file;
    }
    await this.takeIn(file);
  }

  /** Merges what `file`, the Drawing's as it is now, holds into the Editor if it was written since it was last read or written here. */
  private async takeIn(file: StoredFile | undefined): Promise<void> {
    if (!file || sameStamp(file, this.stamp)) return;
    const bytes = await file.bytes();
    const wasSaved = !this.hasUnsavedChanges;
    try {
      this.editor.mergeSynced(bytes);
    } catch {
      return; // Not a Drawing: left alone, our next save replaces it.
    }
    this.stamp = stampOf(file);
    // With nothing of ours unsaved the Scene now is what the file holds;
    // otherwise the next save writes the merged Scene.
    if (wasSaved) this.savedRevision = this.editor.revision();
    if (!this.closed) this.onMerged?.();
  }

  private async renamedTo(
    names: string[],
  ): Promise<{ name: string; file: StoredFile } | undefined> {
    const ours = this.editor.save();
    const same: { name: string; file: StoredFile }[] = [];
    for (const name of names) {
      if (name === this.name) continue;
      const file = await this.store.file(name);
      const bytes = await file?.bytes();
      if (file && bytes && this.core.areSameDrawing(ours, bytes))
        same.push({ name, file: { ...file, bytes: async () => bytes } });
    }
    return same.length === 1 ? same[0] : undefined;
  }

  /** The Drawing's file exactly as stored, with every change so far saved into it. */
  async file(): Promise<Uint8Array> {
    await this.saveNow();
    return this.store.open(this.name);
  }

  /**
   * Leaves the Drawing and saves everything: a text being edited is committed
   * as typed (its Text view is gone with the Canvas, before it could end the
   * editing). An empty Scene (with what Sync wrote taken in) is not worth a
   * file: it is not saved, and a file that exists is removed, also if the
   * Drawing was emptied just now. Nothing is written after that.
   *
   * False if the changes could not be saved: the Drawing is not left then, holds them, and can be
   * closed again.
   */
  async close(): Promise<boolean> {
    if (!this.closed && !this.deleted) {
      this.editor.commitText();
      this.stopTimer();
      const writes = this.enqueue(this.saveViewport(), () => this.saveScene());
      this.closed = true;
      // Whatever failed, what counts is whether the changes are in the file.
      await writes.catch(() => {});
      this.closed = this.deleted || !this.hasUnsavedChanges;
      return this.closed;
    }
    await this.writes;
    return true;
  }

  private get hasUnsavedChanges(): boolean {
    return this.editor.revision() !== this.savedRevision;
  }

  private stopTimer(): void {
    clearTimeout(this.timer);
    this.timer = undefined;
  }

  /** A failure to cache costs only the viewport: the Drawing opens at the default or at an older one. */
  private saveViewport(): () => Promise<void> {
    const viewport = this.editor.viewport();
    if (sameViewport(viewport, this.savedViewport)) return async () => {};
    return async () => {
      try {
        await this.store.saveViewport(viewport, this.name);
        this.savedViewport = viewport;
      } catch {}
    };
  }

  /**
   * Writes the Scene, with what Sync wrote into the file taken in first. Once
   * the Drawing is left, an empty Scene removes the file instead. A failed
   * save keeps the changes unsaved: the next change or the next `saveNow`
   * tries again.
   */
  private async saveScene(): Promise<void> {
    let savedRevision: number | undefined;
    let stamp: FileStamp | undefined;
    try {
      stamp = await this.store.update(this.name, async (current) => {
        await this.takeIn(current);
        const isLeftEmpty = this.closed && this.editor.elementCount() === 0;
        if (!isLeftEmpty && !this.hasUnsavedChanges) return "keep";
        savedRevision = this.editor.revision();
        return isLeftEmpty ? "remove" : this.editor.save();
      });
    } catch {
      return;
    }
    if (savedRevision === undefined) return;
    this.savedRevision = savedRevision;
    if (stamp) {
      this.stamp = stamp;
      await this.exchangeWithDisk();
    }
  }

  /** Exchanges the Drawing's file with its Disk File, if it has one, and takes in what that changed. An untied Drawing costs nothing here. */
  private async exchangeWithDisk(): Promise<void> {
    if (!this.diskFiles || !this.diskFile) return;
    const result = await this.diskFiles.exchange(this.name);
    if (result.kind === "exchanged") await this.takeIn(await this.store.file(this.name));
    if (result.kind === "tieEnded") this.lostFile = result.file;
    await this.showDiskFile(result.kind === "tieEnded");
  }

  /** Reads the tie again, and tells `onDiskFileChange` if it changed (or `lost`). */
  private async showDiskFile(lost = false): Promise<void> {
    const before = this.diskFile;
    this.diskFile = await this.diskFiles?.state(this.name);
    if (lost || before?.file !== this.diskFile?.file || before?.allowed !== this.diskFile?.allowed)
      this.onDiskFileChange?.();
  }

  /** Runs `steps` after the writes asked for before. One that fails rejects what is returned, not the writes after it. */
  private enqueue(...steps: (() => Promise<void>)[]): Promise<void> {
    const run = this.writes.then(async () => {
      for (const step of steps) await step();
    });
    this.writes = run.catch(() => {});
    return run;
  }
}

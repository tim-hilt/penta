import { type NoteStore, attachmentTargets } from "../core/Core";
import type { Tag } from "../tasks/TasksModel";
import type { NoteFiles } from "./NoteFiles";

/** A Note as a row of the list shows it: a plain copy, as the core's objects must be freed. */
export interface ListedNote {
  id: string;
  title: string;
  /** The Body's line to show when the Title is empty. */
  preview: string;
  tags: string[];
}

/** A Note's Title and Body as typed, with its Tags in the order they were added. */
export interface NoteText {
  title: string;
  body: string;
  tags: string[];
}

/** How long typing pauses before the list is told of it, in milliseconds. */
const typingPause = 500;

/**
 * The Notes Context's state: the list of Notes and the open Note, from the
 * core's store, saved to storage after each change. It only forwards to the store;
 * every Notes rule lives in the core. A port of the Swift `NotesModel`.
 */
export class NotesModel {
  /** What `notes` and `tagsInUse` give, read since the files last changed; read again on demand. */
  private listed: ListedNote[] | undefined;
  private used: string[] | undefined;
  /** Running while the list has not been told of what was typed. */
  private listChange: ReturnType<typeof setTimeout> | undefined;
  /** The open Note's ID. */
  openId: string | undefined;
  /** Text of the open Note's Body that the editor scrolls to and highlights once; it clears it. */
  revealing: string | undefined;
  /** The Note just added and not yet left: its editor takes the focus on the Title. */
  newId: string | undefined;
  /** Why the last save failed; none after one that worked. */
  failure: string | undefined;
  /** How often Sync changed the files: when it grows, an open editor takes the Note as saved. */
  syncs = 0;
  /** The Attachments the open Note started with or added, for release when it is left. */
  private releasable: string[] = [];
  /** Called after the rows, the open Note or the failure changed. */
  onChange: () => void = () => {};
  /** Called where only the rows changed: once typing pauses, so that a keystroke doesn't read every Note again. */
  onListChange: () => void = () => {};
  /** Called with the ID of each Note opened. */
  onOpened: (id: string) => void = () => {};
  /** The Tag the user narrowed the list to, even if no Note carries it any more. */
  private chosenTag: string | undefined;

  constructor(
    private readonly files: NoteFiles,
    /** The known Tags with their Tag Colors. */
    readonly knownTags: () => Tag[] = () => [],
  ) {}

  private get store() {
    return this.files.store;
  }

  /** The Notes the list shows, newest changed first: those carrying `tagFilter`, or all. */
  get notes(): readonly ListedNote[] {
    return (this.listed ??= this.readNotes());
  }

  /** The Tags some Note carries, by Relevance: what the list can be narrowed to. */
  get tagsInUse(): readonly string[] {
    return (this.used ??= this.store.tagsInUse());
  }

  /** The Tag the list is narrowed to; `undefined` for "All Notes", which it drops back to once no Note carries its Tag. */
  get tagFilter(): string | undefined {
    return this.chosenTag !== undefined && this.tagsInUse.includes(this.chosenTag)
      ? this.chosenTag
      : undefined;
  }

  set tagFilter(tag: string | undefined) {
    this.chosenTag = tag;
    this.changed();
  }

  /** Settles when what was changed is saved. */
  get saving(): Promise<void> {
    return this.files.save().catch(() => {});
  }

  /** Adds a Note with the Title (none if blank), carrying the Tag the list is narrowed to, and opens it, for its Title to be typed. */
  add(title = ""): void {
    const tag = this.tagFilter;
    const note = this.store.create(tag === undefined ? [] : [tag]);
    const id = note.id;
    note.free();
    this.newId = id;
    if (title.trim() !== "") this.save(id, title.trim(), "");
    this.open(id);
  }

  /** Opens the Note `id`, or none; leaving a Note discards it if it is empty. `match` is text of its Body to reveal (see `revealing`). */
  open(id: string | undefined, match?: string): void {
    this.revealing = match;
    if (id === this.openId) {
      if (match !== undefined) this.tell();
      return;
    }
    this.leave();
    this.openId = id;
    if (id !== undefined) this.onOpened(id);
    this.releasable = id === undefined ? [] : attachmentTargets(this.note(id)?.body ?? "");
    if (id !== this.newId) this.newId = undefined;
    this.changed();
  }

  /** Leaving the open Note: releases its Attachments that no Note shows any more, then discards it if it is empty. */
  private leave(): void {
    const id = this.openId;
    if (id === undefined) return;
    if (this.releasable.length > 0) this.store.releaseAttachments(id, this.releasable);
    this.store.discardIfEmpty(id);
  }

  /** Keeps a PNG, JPEG, GIF, WebP, MP4 or MOV beside the Note `id`; its reference, or `undefined` for any other format. */
  addAttachment(id: string, bytes: Uint8Array): string | undefined {
    let reference: string;
    try {
      reference = this.store.addAttachment(id, bytes);
    } catch {
      return undefined;
    }
    if (id === this.openId) this.releasable.push(reference);
    this.changed();
    return reference;
  }

  /** The bytes of the Attachment `reference` names beside the Notes; `undefined` if there is none. */
  readAttachment(reference: string): Promise<Uint8Array | undefined> {
    return this.files.readAttachment(reference);
  }

  /** The Note `id` as last saved. */
  note(id: string): NoteText | undefined {
    try {
      const note = this.store.read(id);
      const text = { title: note.title, body: note.body, tags: note.tags };
      note.free();
      return text;
    } catch {
      return undefined;
    }
  }

  /** Saves the Title and Body as typed; the list hears of it once typing pauses (`onListChange`). */
  save(id: string, title: string, body: string): void {
    try {
      this.store.edit(id, title, body).free();
    } catch {
      return;
    }
    // Its Tags are as they were.
    this.listed = undefined;
    this.persist();
    clearTimeout(this.listChange);
    this.listChange = setTimeout(() => this.onListChange(), typingPause);
  }

  /** Gives the Note exactly `tags`, in one write; an invalid Tag saves nothing. */
  async setTags(id: string, tags: string[]): Promise<void> {
    await this.files.refreshTags();
    try {
      this.store.setTags(id, tags).free();
    } catch {
      // The Note is gone, or a Tag is invalid: nothing was changed.
    }
    this.changed();
  }

  /** Takes `tag` off every Note, as part of Delete a Tag. */
  removeTagEverywhere(tag: string): void {
    this.store.removeTagEverywhere(tag);
    this.changed();
  }

  /**
   * Renames a Tag on the Notes by `rename`, the core's one Rename across the Contexts, handed the
   * store; the list follows the Tag if it was narrowed to it.
   */
  renameTag(old: string, name: string, rename: (store: NoteStore) => void): void {
    try {
      rename(this.store);
      if (this.chosenTag === old) this.chosenTag = name;
    } finally {
      this.changed();
    }
  }

  /** The Note as text to copy: its Title, then its Body after a blank line; either may be missing. */
  copyText(id: string): string {
    const { title = "", body = "" } = this.note(id) ?? {};
    return [title, body].filter((part) => part !== "").join("\n\n");
  }

  /** Whether Deleting the Note asks first: its Body has text. */
  confirmsDelete(id: string): boolean {
    return (this.note(id)?.body ?? "") !== "";
  }

  /** Deletes the Note; the open one closes. */
  delete(id: string): void {
    if (this.openId === id) {
      this.openId = undefined;
      this.releasable = [];
    }
    this.store.delete(id);
    this.changed();
  }

  /**
   * Sync or another tab wrote or deleted Note files: reads them again. An
   * open Note they Deleted closes.
   */
  async syncDidChange(): Promise<void> {
    await this.files.reload();
    if (this.openId !== undefined && !this.note(this.openId)) {
      this.openId = this.newId = undefined;
      this.releasable = [];
    }
    this.syncs += 1;
    this.changed();
  }

  /** Saves what changed, then tells the view. */
  private changed(): void {
    this.listed = this.used = undefined;
    this.persist();
    this.tell();
  }

  /** Tells the view that anything may have changed, the list included. */
  private tell(): void {
    clearTimeout(this.listChange);
    this.onChange();
  }

  /** Saves what changed in the store, and what failed to be before; says why if that fails. */
  persist(): void {
    this.files.save().then(
      () => this.setFailure(undefined),
      (error: unknown) => this.setFailure(error instanceof Error ? error.message : String(error)),
    );
  }

  private setFailure(failure: string | undefined): void {
    if (failure === this.failure) return;
    this.failure = failure;
    this.tell();
  }

  private readNotes(): ListedNote[] {
    const { store } = this;
    const tag = this.tagFilter;
    const rows = tag === undefined ? store.notes() : store.notesTagged(tag);
    return rows.map((note) => {
      const row = { id: note.id, title: note.title, preview: note.preview, tags: note.tags };
      note.free();
      return row;
    });
  }
}

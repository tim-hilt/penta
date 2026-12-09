import type { BookmarkStore, NoteStore, TaskStore } from "../core/Core";
import { CommandInputs, CommandSearch, TaskQuickAdd } from "../core/Core";
import type { AppearanceChoice } from "../settings/Appearance";
import { clientNow } from "../tasks/TasksModel";
import type { ItemRef } from "./RecentItems";

/** The Contexts whose Items the Command Menu finds. */
export type ItemContext = "tasks" | "notes" | "drawings" | "bookmarks";

/** An Item found, as a plain copy of the core's row (those must be freed). */
export interface ItemRow {
  kind: "item";
  context: ItemContext;
  id: string;
  /** Blank for a Note without a Title. */
  title: string;
  snippet: string;
  /** The match in `snippet`: `matchStart` up to `matchEnd`. */
  matchStart: number;
  matchEnd: number;
  /** 1 to 4 for a Task, else `undefined`. */
  priority: number | undefined;
  tags: string[];
}

/** What a Command does, as the core names it. */
export type CommandKind =
  | "new-task"
  | "new-note"
  | "new-drawing"
  | "save-bookmark"
  | "open-file"
  | "import-file"
  | "save-as"
  | "save-copy"
  | "go-to"
  | "settings"
  | "filter"
  | "theme"
  | "appearance";

/** A Theme or Appearance, to preview or keep. */
export type Look = { kind: "theme"; id: string } | { kind: "appearance"; choice: AppearanceChoice };

/** A Command, as a plain copy of the core's row. */
export interface CommandRow {
  kind: "command";
  command: CommandKind;
  /** Its name, e.g. "Go to Notes" or "New Task 'Buy milk'". */
  label: string;
  /** The Title or name of a new Task, Note or Drawing (blank for none), the Address for Save Bookmark, the id of a Filter or Theme, the choice of an Appearance; empty otherwise. */
  argument: string;
  /** The Context `go-to` goes to. */
  context: ItemContext | undefined;
  /** A Theme or Appearance that is in effect. */
  current: boolean;
}

export type Row = ItemRow | CommandRow;

/** The Disk File Commands: Open…, Import…, Save As… and Save a Copy…. */
export type DiskFileCommand = "open" | "import" | "save-as" | "save-copy";

/** What the Commands do, which the app knows how to. */
export interface Host {
  /** Opens the Item `id` of `context`; `match` is the text its Body matched, to scroll to and highlight, as written there. */
  openItem(context: ItemContext, id: string, match?: string): void;
  /** Adds a Task where the user is, without switching Context; false if it could not be added. */
  addTask(task: {
    title: string;
    priority: number | undefined;
    tags: string[];
    due: string | undefined;
  }): boolean;
  /** Opens the New Task sheet in Tasks. */
  openNewTaskSheet(): void;
  /** Creates a Note with this Title (blank for none) and opens it. */
  newNote(title: string): void;
  /** Creates a Drawing with this name (blank for a default) and opens it. */
  newDrawing(name: string): void;
  /** Saves the Address, or opens its Bookmark if it is Saved already. */
  saveBookmark(address: string): Promise<void>;
  /** Does what the main menu or the Gallery's folder menu does for it, showing the Drawings first. */
  diskFile(command: DiskFileCommand): void;
  goTo(context: ItemContext): void;
  openSettings(): void;
  /** Switches to Tasks and shows the Filter. */
  openFilter(id: string): void;
  /** Shows the Theme or Appearance without keeping it; `undefined` brings the kept ones back. */
  previewLook(look: Look | undefined): void;
  /** Keeps the Theme or Appearance, as the setting Settings shows. */
  keepLook(look: Look): void;
  /** Tells the user briefly that something was done. */
  confirm(message: string): void;
}

/** What the Command Menu searches, as the app has it now. */
export interface Sources {
  /** The stores; Sync may replace them, so they are asked for at each use. */
  stores(): { tasks: TaskStore; notes: NoteStore; bookmarks: BookmarkStore };
  /** The Drawings: ID, name and when it changed (ISO 8601). */
  drawings(): { id: string; name: string; changed: string }[];
  /** Where the Command Menu is opened from. */
  context(): ItemContext;
  /** The Themes (Custom ones too) and the kept Theme and Appearance; never a previewed one. */
  look(): { themes: { id: string; name: string }[]; theme: string; appearance: AppearanceChoice };
  /** The text on the clipboard, empty if there is none or it may not be read. */
  clipboard(): Promise<string>;
  /** The Items opened last on this Device, newest first. */
  recent(): ItemRef[];
  /** What the browser and the app can do with Disk Files now: Open… and Save As… need `canKeep`, Save As… and Save a Copy… an open Drawing. */
  diskFiles(): { canKeep: boolean; drawingOpen: boolean };
}

/** Notes and Bookmarks whose text is scanned between two looks at the clock. */
const SLICE = 40;

/** How long the scan runs before it yields to input, in ms: well within a frame. */
const BUDGET = 8;

/** Lets input be handled before the next slice. */
const yieldToInput = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

/** The Theme or Appearance a Command row is, if it is one. */
function lookOf(row: Row | undefined): Look | undefined {
  if (row?.kind !== "command") return undefined;
  if (row.command === "theme") return { kind: "theme", id: row.argument };
  if (row.command === "appearance")
    return { kind: "appearance", choice: row.argument as AppearanceChoice };
  return undefined;
}

const sameLook = (a: Look | undefined, b: Look | undefined): boolean =>
  JSON.stringify(a) === JSON.stringify(b);

const sameRow = (a: Row, b: Row): boolean =>
  a.kind === "item"
    ? b.kind === "item" && a.context === b.context && a.id === b.id
    : b.kind === "command" && a.label === b.label;

/**
 * The Command Menu's state: the rows of what is typed (a Quick Add, which the
 * field shows and edits; call `refresh` after it changed) and the selection.
 * The core finds the Commands and Items and says what a Command is; `run` does
 * it, through the `Host`. The name matches show at once and the
 * text matches are added slice by slice, so typing never waits on the scan. A
 * newer query ends the scan of the older one, whose rows are never shown.
 * An empty field lists the recently opened Items.
 * A Theme or Appearance row previews while it is selected; only running it keeps it, and
 * moving away or closing brings the kept ones back.
 */
export class CommandMenuModel {
  isOpen = false;
  /** What is typed, Shortcuts included. */
  readonly quickAdd = new TaskQuickAdd();
  rows: Row[] = [];
  /** The index of the selected row; 0 (the first) whenever the rows change. */
  selected = 0;
  /** Called after anything above changed. */
  onChange: () => void = () => {};
  /** The newest query's number; a scan of another one stops. */
  private generation = 0;
  private search: CommandSearch | undefined;
  private clipboard = "";
  /** The Theme or Appearance shown without being kept. */
  private previewed: Look | undefined;

  constructor(
    private readonly sources: Sources,
    private readonly host: Host,
    private readonly yielding: () => Promise<void> = yieldToInput,
  ) {}

  /** What is typed, trimmed; empty if nothing. */
  get query(): string {
    return this.quickAdd.text().trim();
  }

  /** Opens the menu, empty. */
  open(): void {
    if (this.isOpen) return;
    this.isOpen = true;
    this.clipboard = "";
    this.quickAdd.replace(0, this.quickAdd.text().length, "");
    this.refresh();
    void this.sources.clipboard().then((text) => {
      if (!this.isOpen || text === this.clipboard) return;
      this.clipboard = text;
      this.refresh();
    });
  }

  close(): void {
    if (!this.isOpen) return;
    this.isOpen = false;
    this.generation++;
    this.drop();
    this.rows = [];
    this.syncPreview();
    this.onChange();
  }

  toggle(): void {
    if (this.isOpen) this.close();
    else this.open();
  }

  /** Searches for what is typed now, ending the scan of the one before. */
  refresh(): void {
    const generation = ++this.generation;
    this.drop();
    try {
      const { tasks, notes, bookmarks } = this.sources.stores();
      const look = this.sources.look();
      const { canKeep, drawingOpen } = this.sources.diskFiles();
      const drawings = this.sources
        .drawings()
        .flatMap((drawing) => [drawing.id, drawing.name, drawing.changed]);
      const inputs = new CommandInputs(
        this.sources.context(),
        drawings,
        this.clipboard,
        look.themes.flatMap((theme) => [theme.id, theme.name]),
        look.theme,
        look.appearance,
        this.sources.recent().flatMap((item) => [item.context, item.id]),
      );
      inputs.setDiskFiles(canKeep, drawingOpen);
      try {
        this.search = new CommandSearch(tasks, notes, bookmarks, inputs, this.quickAdd);
      } finally {
        inputs.free();
      }
    } catch {
      this.search = undefined;
    }
    this.show(false);
    if (this.search && !this.search.isDone()) void this.scan(generation);
  }

  /** Moves the selection by `delta` rows, not past either end. */
  move(delta: number): void {
    if (this.rows.length === 0) return;
    this.selected = Math.min(this.rows.length - 1, Math.max(0, this.selected + delta));
    this.syncPreview();
    this.onChange();
  }

  /**
   * A tap on the row `index`: on touch, the first tap on a Theme or Appearance only previews it
   * and a second one on the same row keeps it; any other row runs at once.
   */
  tap(index: number): void {
    if (lookOf(this.rows[index]) && index !== this.selected) {
      this.selected = index;
      this.syncPreview();
      this.onChange();
    } else this.run(index);
  }

  /** Runs the row `index` (the selected one if not given): opens the Item, or does what the Command is. */
  run(index = this.selected): void {
    const row = this.rows[index];
    if (!row) return;
    if (row.kind === "item") {
      this.close();
      const matched = row.snippet.slice(row.matchStart, row.matchEnd);
      this.host.openItem(
        row.context,
        row.id,
        row.context === "notes" && matched !== "" ? matched : undefined,
      );
      return;
    }
    const { host } = this;
    switch (row.command) {
      case "filter":
        this.close();
        return host.openFilter(row.argument);
      case "theme":
      case "appearance": {
        const look = lookOf(row)!;
        this.previewed = undefined;
        this.close();
        return host.keepLook(look);
      }
      case "new-task":
        return this.addTask(row.argument);
      case "new-note":
        this.close();
        return host.newNote(row.argument);
      case "new-drawing":
        this.close();
        return host.newDrawing(row.argument);
      case "save-bookmark":
        this.close();
        return void host.saveBookmark(row.argument);
      case "open-file":
        return this.diskFile("open");
      case "import-file":
        return this.diskFile("import");
      case "save-as":
        return this.diskFile("save-as");
      case "save-copy":
        return this.diskFile("save-copy");
      case "go-to":
        this.close();
        return host.goTo(row.context ?? "tasks");
      case "settings":
        this.close();
        return host.openSettings();
    }
  }

  private diskFile(command: DiskFileCommand): void {
    this.close();
    this.host.diskFile(command);
  }

  /**
   * Adds a Task titled `title` (what is typed without Shortcuts, if not given) with the Priority
   * and Tags typed, whatever row is selected; a blank Title opens the New Task sheet instead.
   * Closes the menu and confirms; if the Task could not be added the menu stays.
   */
  addTask(title = this.quickAdd.title()): void {
    const { quickAdd, host } = this;
    const task = {
      title,
      priority: quickAdd.priority(),
      tags: quickAdd.tags(),
      due: quickAdd.due(...clientNow()),
    };
    if (title === "") {
      this.close();
      return host.openNewTaskSheet();
    }
    if (!host.addTask(task)) return;
    this.close();
    host.confirm("Task added");
  }

  private async scan(generation: number): Promise<void> {
    for (;;) {
      await this.yielding();
      const search = this.search;
      if (generation !== this.generation || !search) return;
      const { tasks, notes, bookmarks } = this.sources.stores();
      const started = performance.now();
      let more: boolean;
      do more = search.step(tasks, notes, bookmarks, SLICE);
      while (more && performance.now() - started < BUDGET);
      this.show(true);
      if (!more) return;
    }
  }

  /** Shows the core's rows; the selection stays on its row if `keepSelection` and it is still there, else it is the first. */
  private show(keepSelection: boolean): void {
    const kept = keepSelection ? this.rows[this.selected] : undefined;
    const found = this.search?.rows() ?? [];
    this.rows = found.map((row) => {
      const copy: Row =
        row.kind === "item"
          ? {
              kind: "item",
              context: row.context as ItemContext,
              id: row.id,
              title: row.title,
              snippet: row.snippet,
              matchStart: row.matchedStart,
              matchEnd: row.matchedEnd,
              priority: row.priority === 0 ? undefined : row.priority,
              tags: row.tags,
            }
          : {
              kind: "command",
              command: row.kind as CommandKind,
              label: row.title,
              argument: row.id,
              context: row.context === "" ? undefined : (row.context as ItemContext),
              current: row.current,
            };
      row.free();
      return copy;
    });
    const at = kept ? this.rows.findIndex((row) => sameRow(row, kept)) : -1;
    this.selected = Math.max(at, 0);
    this.syncPreview();
    this.onChange();
  }

  /** Shows what the selected row previews, or the kept look if it previews none. */
  private syncPreview(): void {
    const look = this.isOpen ? lookOf(this.rows[this.selected]) : undefined;
    if (sameLook(look, this.previewed)) return;
    this.previewed = look;
    this.host.previewLook(look);
  }

  private drop(): void {
    this.search?.free();
    this.search = undefined;
  }
}

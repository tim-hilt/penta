import type { BookmarkStore, NoteStore, TaskStore } from "../core/Core";
import type { CommandAction, CommandRow as CoreRow } from "../core/Core";
import { CommandAppearance, CommandContext, CommandSearch, TaskQuickAdd } from "../core/Core";
import type { AppearanceChoice } from "../settings/Appearance";
import { quickAddDue } from "../tasks/TasksModel";
import type { ItemRef } from "./RecentItems";

/** The Contexts whose Items the Command Menu finds. */
export type ItemContext = "tasks" | "notes" | "drawings" | "bookmarks";

/** The core's Context for each of ours; the web app has no Books. */
const CONTEXTS: Record<ItemContext, CommandContext> = {
  tasks: CommandContext.Tasks,
  notes: CommandContext.Notes,
  drawings: CommandContext.Drawings,
  bookmarks: CommandContext.Bookmarks,
};

/** Our Context for the core's, `undefined` for Books. */
const contextOf = (context: CommandContext): ItemContext | undefined =>
  (Object.keys(CONTEXTS) as ItemContext[]).find((name) => CONTEXTS[name] === context);

const APPEARANCES: Record<AppearanceChoice, CommandAppearance> = {
  system: CommandAppearance.System,
  light: CommandAppearance.Light,
  dark: CommandAppearance.Dark,
};

/** Our choice for the core's. */
const choiceOf = (appearance: CommandAppearance): AppearanceChoice =>
  (Object.keys(APPEARANCES) as AppearanceChoice[]).find(
    (choice) => APPEARANCES[choice] === appearance,
  )!;

/** An Item found, as a plain copy of the core's row. */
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
  | "appearance";

/** A Command, as a plain copy of the core's row. */
export interface CommandRow {
  kind: "command";
  command: CommandKind;
  /** Its name, e.g. "Go to Notes" or "New Task 'Buy milk'". */
  label: string;
  /** The Title or name of a new Task, Note or Drawing (blank for none), the Address for Save Bookmark, the id of a Filter, the choice of an Appearance; empty otherwise. */
  argument: string;
  /** The Context `go-to` goes to. */
  context: ItemContext | undefined;
  /** The Appearance that is in effect. */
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
  /** Shows the Appearance without keeping it; `undefined` brings the kept one back. */
  previewAppearance(choice: AppearanceChoice | undefined): void;
  /** Keeps the Appearance, as the setting Settings shows. */
  keepAppearance(choice: AppearanceChoice): void;
  /** Tells the user briefly that something was done. */
  confirm(message: string): void;
}

/** What the Command Menu searches, as the app has it now. */
export interface Sources {
  stores: { tasks: TaskStore; notes: NoteStore; bookmarks: BookmarkStore };
  /** The Drawings: ID, name and when it changed (ISO 8601). */
  drawings(): { id: string; name: string; changed: string }[];
  /** Where the Command Menu is opened from. */
  context(): ItemContext;
  /** The kept Appearance; never a previewed one. */
  appearance(): AppearanceChoice;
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

/** The Appearance a Command row is, if it is one. */
const appearanceOf = (row: Row | undefined): AppearanceChoice | undefined =>
  row?.kind === "command" && row.command === "appearance"
    ? (row.argument as AppearanceChoice)
    : undefined;

const sameRow = (a: Row, b: Row): boolean =>
  a.kind === "item"
    ? b.kind === "item" && a.context === b.context && a.id === b.id
    : b.kind === "command" && a.label === b.label;

/** The Commands the core names, as a `CommandKind` with its argument; the web app has no Books. */
function commandOf(
  action: CommandAction,
): { kind: CommandKind; argument: string; context?: ItemContext } | undefined {
  switch (action.tag) {
    case "NewTask":
      return { kind: "new-task", argument: action.field0 };
    case "NewNote":
      return { kind: "new-note", argument: action.field0 };
    case "NewDrawing":
      return { kind: "new-drawing", argument: action.field0 };
    case "SaveBookmark":
      return { kind: "save-bookmark", argument: action.field0 };
    case "OpenFile":
      return { kind: "open-file", argument: "" };
    case "ImportFile":
      return { kind: "import-file", argument: "" };
    case "SaveAs":
      return { kind: "save-as", argument: "" };
    case "SaveACopy":
      return { kind: "save-copy", argument: "" };
    case "GoTo":
      return { kind: "go-to", argument: "", context: contextOf(action.field0) };
    case "Settings":
      return { kind: "settings", argument: "" };
    case "Filter":
      return { kind: "filter", argument: action.field0 };
    case "Appearance":
      return { kind: "appearance", argument: choiceOf(action.field0) };
    case "ImportBook":
      return undefined;
  }
}

/** Our row for the core's; `undefined` for one the web app cannot show (Books). */
function copyOf(row: CoreRow): Row | undefined {
  if (row.tag === "Item") {
    const { item } = row;
    const context = contextOf(item.context);
    if (!context) return undefined;
    return {
      kind: "item",
      context,
      id: item.id,
      title: item.title,
      snippet: item.snippet,
      matchStart: item.matchedStart,
      matchEnd: item.matchedEnd,
      priority: item.priority === 0 ? undefined : item.priority,
      tags: item.tags,
    };
  }
  const command = commandOf(row.action);
  if (!command) return undefined;
  return {
    kind: "command",
    command: command.kind,
    label: row.label,
    argument: command.argument,
    context: command.context,
    current: row.current,
  };
}

/**
 * The Command Menu's state: the rows of what is typed (a Quick Add, which the
 * field shows and edits; call `refresh` after it changed) and the selection.
 * The core finds the Commands and Items and says what a Command is; `run` does
 * it, through the `Host`. The name matches show at once and the
 * text matches are added slice by slice, so typing never waits on the scan. A
 * newer query ends the scan of the older one, whose rows are never shown.
 * An empty field lists the recently opened Items.
 * An Appearance row previews while it is selected; only running it keeps it, and
 * moving away or closing brings the kept one back.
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
  /** The Appearance shown without being kept. */
  private previewed: AppearanceChoice | undefined;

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
      const { tasks, notes, bookmarks } = this.sources.stores;
      const { canKeep, drawingOpen } = this.sources.diskFiles();
      this.search = CommandSearch.start(
        tasks,
        notes,
        bookmarks,
        {
          drawings: this.sources.drawings(),
          from: CONTEXTS[this.sources.context()],
          clipboard: this.clipboard,
          appearance: APPEARANCES[this.sources.appearance()],
          recent: this.sources
            .recent()
            .map((item) => ({ context: CONTEXTS[item.context], id: item.id })),
          canKeep,
          drawingOpen,
        },
        this.quickAdd,
      );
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
   * A tap on the row `index`: on touch, the first tap on an Appearance only previews it
   * and a second one on the same row keeps it; any other row runs at once.
   */
  tap(index: number): void {
    if (appearanceOf(this.rows[index]) && index !== this.selected) {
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
      case "appearance": {
        const choice = appearanceOf(row)!;
        this.previewed = undefined;
        this.close();
        return host.keepAppearance(choice);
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
      due: quickAddDue(quickAdd),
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
      const started = performance.now();
      let more: boolean;
      do more = search.step(SLICE);
      while (more && performance.now() - started < BUDGET);
      this.show(true);
      if (!more) return;
    }
  }

  /** Shows the core's rows; the selection stays on its row if `keepSelection` and it is still there, else it is the first. */
  private show(keepSelection: boolean): void {
    const kept = keepSelection ? this.rows[this.selected] : undefined;
    const found = this.search?.rows() ?? [];
    this.rows = found.flatMap((row) => copyOf(row) ?? []);
    const at = kept ? this.rows.findIndex((row) => sameRow(row, kept)) : -1;
    this.selected = Math.max(at, 0);
    this.syncPreview();
    this.onChange();
  }

  /** Shows what the selected row previews, or the kept Appearance if it previews none. */
  private syncPreview(): void {
    const choice = this.isOpen ? appearanceOf(this.rows[this.selected]) : undefined;
    if (choice === this.previewed) return;
    this.previewed = choice;
    this.host.previewAppearance(choice);
  }

  private drop(): void {
    this.search?.free();
    this.search = undefined;
  }
}

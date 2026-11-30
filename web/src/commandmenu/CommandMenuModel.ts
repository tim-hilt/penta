import type { BookmarkStore, NoteStore, TaskStore } from "../core/Core";
import { CommandSearch } from "../core/Core";

/** The Contexts whose Items the Command Menu finds. */
export type ItemContext = "tasks" | "notes" | "drawings" | "bookmarks";

/** An Item found, as a plain copy of the core's row (those must be freed). */
export interface ItemRow {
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

/** What the Command Menu searches, as the app has it now. */
export interface Sources {
  /** The stores; Sync may replace them, so they are asked for at each use. */
  stores(): { tasks: TaskStore; notes: NoteStore; bookmarks: BookmarkStore };
  /** The Drawings: ID, name and when it changed (ISO 8601). */
  drawings(): { id: string; name: string; changed: string }[];
  /** Where the Command Menu is opened from. */
  context(): ItemContext;
}

/** Notes and Bookmarks whose text is scanned between two yields to input. */
const SLICE = 40;

/** Lets input be handled before the next slice. */
const yieldToInput = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

/**
 * The Command Menu's state: the rows of the query typed, the selection, and
 * the open Item. The core finds the Items; the name matches show at once and the
 * text matches are added slice by slice, so typing never waits on the scan. A
 * newer query ends the scan of the older one, whose rows are never shown.
 */
export class CommandMenuModel {
  isOpen = false;
  query = "";
  rows: ItemRow[] = [];
  /** The index of the selected row; 0 (the first) whenever the rows change. */
  selected = 0;
  /** Called after anything above changed. */
  onChange: () => void = () => {};
  /** The newest query's number; a scan of another one stops. */
  private generation = 0;
  private search: CommandSearch | undefined;

  constructor(
    private readonly sources: Sources,
    /** Opens the Item `id` of `context`. */
    private readonly openItem: (context: ItemContext, id: string) => void,
    private readonly yielding: () => Promise<void> = yieldToInput,
  ) {}

  /** Opens the menu, empty. */
  open(): void {
    if (this.isOpen) return;
    this.isOpen = true;
    this.type("");
  }

  close(): void {
    if (!this.isOpen) return;
    this.isOpen = false;
    this.generation++;
    this.drop();
    this.query = "";
    this.rows = [];
    this.onChange();
  }

  toggle(): void {
    if (this.isOpen) this.close();
    else this.open();
  }

  /** Searches for `text`, ending the scan of the one before. */
  type(text: string): void {
    const generation = ++this.generation;
    this.query = text;
    this.drop();
    try {
      const { tasks, notes, bookmarks } = this.sources.stores();
      const drawings = this.sources
        .drawings()
        .flatMap((drawing) => [drawing.id, drawing.name, drawing.changed]);
      this.search = new CommandSearch(
        tasks,
        notes,
        bookmarks,
        drawings,
        this.sources.context(),
        text,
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
    this.onChange();
  }

  /** Opens the row `index` (the selected one if not given) and closes the menu. */
  run(index = this.selected): void {
    const row = this.rows[index];
    if (!row) return;
    this.close();
    this.openItem(row.context, row.id);
  }

  private async scan(generation: number): Promise<void> {
    for (;;) {
      await this.yielding();
      const search = this.search;
      if (generation !== this.generation || !search) return;
      const { tasks, notes, bookmarks } = this.sources.stores();
      const more = search.step(tasks, notes, bookmarks, SLICE);
      this.show(true);
      if (!more) return;
    }
  }

  /** Shows the core's rows; the selection stays on its row if `keepSelection` and it is still there, else it is the first. */
  private show(keepSelection: boolean): void {
    const kept = keepSelection ? this.rows[this.selected] : undefined;
    const found = this.search?.rows() ?? [];
    this.rows = found.map((row) => {
      const copy: ItemRow = {
        context: row.context as ItemContext,
        id: row.id,
        title: row.title,
        snippet: row.snippet,
        matchStart: row.matchedStart,
        matchEnd: row.matchedEnd,
        priority: row.priority === 0 ? undefined : row.priority,
        tags: row.tags,
      };
      row.free();
      return copy;
    });
    const at = kept
      ? this.rows.findIndex((r) => r.context === kept.context && r.id === kept.id)
      : -1;
    this.selected = Math.max(at, 0);
    this.onChange();
  }

  private drop(): void {
    this.search?.free();
    this.search = undefined;
  }
}

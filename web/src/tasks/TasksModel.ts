import {
  BookmarkStore,
  type Direction,
  type FilterSortKey,
  NoteStore,
  TaskQuickAdd,
  type TaskStore,
  isValidTag,
  renameTag,
  stripForbiddenTagCharacters,
  typedQuery,
  unfinishedQueryTag,
} from "../core/Core";
import { composeDue } from "./Due";
import type { TaskFiles } from "./TaskFiles";

/** The instant (seconds) and zone (minutes east of UTC) the core judges a Filter's dates by. */
export function clientNow(): [number, number] {
  return [Date.now() / 1000, -new Date().getTimezoneOffset()];
}

/**
 * The Due date Quick Add's Shortcuts set now, if any, as `ListedTask.due` has it. The core gives a
 * Due time the UTC offset of now; this one has the offset the zone has on the Due date, which
 * differs across a daylight-saving change (`mon 14:00` typed on the Friday before).
 */
export function quickAddDue(quickAdd: TaskQuickAdd): string | undefined {
  const due = quickAdd.due(...clientNow());
  return due && composeDue({ date: due.slice(0, 10), time: due.slice(11, 16) });
}

/** A Task as a row of the list shows it: a plain copy, as the core's objects must be freed. */
export interface ListedTask {
  id: string;
  title: string;
  /** 1 (highest) to 4. */
  priority: number;
  /** `2025-06-03` or `2025-06-03T14:00+02:00`. */
  due: string | undefined;
  /** Plain text; empty if none. */
  description: string;
  /** In the order they were added. */
  tags: string[];
  /** The Tag Color (`#rrggbb`) of each of `tags` that has one; the others are Default. */
  tagColors: Record<string, string>;
  /** The Parent's ID, if it is a Subtask. */
  parent: string | undefined;
  /** The Parent's Title, if it is a Subtask. */
  parentTitle: string | undefined;
  /** How many of its direct Subtasks are still Open. */
  openSubtasks: number;
  /** Whether it's Blocked by any Task. */
  blocked: boolean;
  /** The Open Tasks it's Blocked by. */
  blockedBy: Blocker[];
}

/** The Tasks a Filter shows under one heading. */
export interface TaskGroup {
  /** The Group-by Tag heading it; `undefined` for the Tasks without a Group, which have no heading. */
  tag: string | undefined;
  /** The Tag Color (`#rrggbb`) of `tag`; `undefined` is Default. */
  color: string | undefined;
  tasks: ListedTask[];
}

/** What a new Task has besides its Title. */
export interface NewTask {
  /** Plain text; none if omitted. */
  description?: string;
  /** 1 (highest) to 4; 4 if omitted. */
  priority?: number;
  /** Tags to add; ones that don't exist yet are created. */
  tags?: string[];
  /** `2025-06-03` or `2025-06-03T14:00+02:00`; none if omitted. */
  due?: string;
}

/** A Tag that exists, with its Tag Color and Relevance. */
export interface Tag {
  name: string;
  /** `#rrggbb`; `undefined` is Default. */
  color: string | undefined;
  relevance: number;
}

/** An Open Task another Task is Blocked by. */
export interface Blocker {
  id: string;
  title: string;
}

/** How a Task is Closed; the toast tells which. */
export type Closing = "done" | "rejected";

/** A Close that can still be Reverted, for the toast. */
export interface PendingClose {
  title: string;
  closing: Closing;
}

/** What the Tasks Context shows: the Filters list, or the Open Tasks a Filter matches. */
export type TasksList = { kind: "filters" } | { kind: "filter"; id: string };

/** How a Filter orders its Tasks: by a key, which has a Direction unless it is Manual. */
export interface Sort {
  key: FilterSortKey;
  direction: Direction | undefined;
}

/** A Filter: a Title and a Query over the Open Tasks' Tags. */
export interface Filter {
  id: string;
  title: string;
  /** As the user typed it. */
  query: string;
  sort: Sort;
  /** The Tags its Tasks are split by, as typed: `@work @private`; empty if it isn't Grouped. */
  groupBy: string;
  /** How many Open Tasks the Query matches. */
  matches: number;
  /** Why the stored Query can't be read; such a Filter matches nothing until it is edited. */
  error: string | undefined;
}

/** What checking a Query text found, without saving it. */
export interface QueryCheck {
  /** Why it can't be read, and where (in characters from its start). */
  problem: { position: number; message: string } | undefined;
  /** The Tags it names that don't exist: allowed, but worth marking. */
  unknown: string[];
}

/** What the edit view changes of a Task. */
export interface TaskEdit {
  title: string;
  description: string;
  priority: number;
  tags: string[];
  /** The Due date; `null` clears it, and omitted keeps the saved one. */
  due?: string | null;
}

/**
 * The Tasks Context's state: the list being shown (the Filters or a Filter's Tasks),
 * from the core's store, which every change is saved from. Views follow
 * `onChange`. Closes are pending, and can be Reverted together, until
 * `revertWindow` milliseconds after the last, or `commit`. A
 * port of the Swift `TasksModel`.
 */
export class TasksModel {
  /** Called after the list or `failure` changed. */
  onChange: () => void = () => {};
  /** Why the last save failed; `undefined` while saves go through. */
  failure: string | undefined;
  /** Called after a change was written to storage, so that Sync follows. */
  onSaved: () => void = () => {};
  /** Called with a Tag before it is Deleted, for the other Contexts to Remove it from their Items first. */
  onTagDeleted: (tag: string) => void = () => {};
  /**
   * Renames a Tag on the Tasks `store` and every other Context's Items, in the core's order. App
   * wires it to the Notes and Bookmarks (`renameInAllContexts`); until then, the Tasks alone.
   */
  renameTagEverywhere: (store: TaskStore, old: string, name: string) => void = (
    store,
    old,
    name,
  ) => {
    const notes = new NoteStore([], []);
    const bookmarks = new BookmarkStore([], []);
    try {
      renameTag(store, notes, bookmarks, old, name);
    } finally {
      notes.free();
      bookmarks.free();
    }
  };
  /** The Closes the toast offers to Revert, first made first. */
  pendingCloses: PendingClose[] = [];
  /** The IDs of the Tasks of the edit view, the first opened first: each Blocker or Subtask opened is pushed. */
  private stack: string[] = [];
  /** Whether the Task on top was last saved with an empty Title, which keeps the stack as it is. */
  private titleMissing = false;
  /** The Groups of the list shown, in order; none for the Filters list. */
  private shownGroups: TaskGroup[] = [];
  /** The Tasks of `shownGroups`, one after another. */
  private shown: ListedTask[] = [];
  private shownList: TasksList = { kind: "filters" };
  private all: Filter[] = [];
  private saving: Promise<void> = Promise.resolve();
  private commitTimer: ReturnType<typeof setTimeout> | undefined;
  /** The local day the lists were last read on, as `Date.toDateString` gives it. */
  private listedOn = "";

  constructor(
    private readonly files: TaskFiles,
    private readonly revertWindow = 5000,
  ) {
    this.reload();
  }

  /** The list shown. */
  get list(): TasksList {
    return this.shownList;
  }

  set list(list: TasksList) {
    this.shownList = list;
    this.reload();
    this.onChange();
  }

  /** Every Filter, in the Filters list's order. */
  get filters(): readonly Filter[] {
    return this.all;
  }

  /** The Filter whose Tasks are shown. */
  get filter(): Filter | undefined {
    const list = this.shownList;
    return list.kind === "filter" ? this.all.find((f) => f.id === list.id) : undefined;
  }

  /** The Task on top of the edit view's stack as last saved; `undefined` if none is shown. */
  get editing(): ListedTask | undefined {
    const id = this.stack.at(-1);
    return id === undefined ? undefined : this.find(id);
  }

  /** How many Tasks the edit view's stack has. */
  get depth(): number {
    return this.stack.length;
  }

  /** Whether the edit view can't be left or popped: the Title on top is empty. */
  get isLeavingBlocked(): boolean {
    return this.titleMissing;
  }

  /** The Tasks of the list shown, in their order, one per Group they are in; none for the Filters list. */
  get tasks(): readonly ListedTask[] {
    return this.shown;
  }

  /**
   * The Groups of the Filter shown: the Tasks without a Group first, then one
   * per Group-by Tag, empty or not. A Filter without Group by is one Group.
   * None for the Filters list.
   */
  get groups(): readonly TaskGroup[] {
    return this.shownGroups;
  }

  /**
   * Shows the edit view of the Open Task `id`, over the list shown if it holds
   * the Task, else over the first Filter in order that does; `undefined` shows none.
   * An unknown or Closed `id` shows the Filters list.
   * The `id` on top of the stack stays as it is, and the one below it is popped
   * to; any other starts a stack of its own.
   */
  openLinked(id: string | undefined): void {
    if (id !== undefined && id === this.stack.at(-1)) return;
    if (id !== undefined && id === this.stack.at(-2)) return this.back();
    this.clearStack();
    if (id !== undefined) {
      const isTask = (task: ListedTask) => task.id === id;
      if (!this.find(id)) {
        this.shownList = { kind: "filters" };
      } else {
        const filters = this.all.map((f): TasksList => ({ kind: "filter", id: f.id }));
        const home = [this.shownList, ...filters].find((list) =>
          this.read(list).some((group) => group.tasks.some(isTask)),
        );
        if (home) this.shownList = home;
        this.stack = [id];
      }
    }
    this.reload();
    this.onChange();
  }

  /**
   * Pushes the Open Task `id`, a Blocker, Subtask or Parent of the one on top,
   * onto the stack; the list shown stays. The Task just below is popped to
   * instead. False, changing nothing, if it is Closed or gone, or while the
   * Title on top is empty.
   */
  open(id: string): boolean {
    if (this.stack.length === 0 || this.titleMissing || !this.find(id)) return false;
    if (id === this.stack.at(-2)) this.stack.pop();
    else this.stack.push(id);
    this.onChange();
    return true;
  }

  /** The direct Subtasks of the Open Task `id`, in Subtask order. */
  subtasks(id: string): ListedTask[] {
    try {
      return this.listed(this.files.store.subtasks(id));
    } catch {
      return [];
    }
  }

  /** Pops the Task on top, to show the one below as last saved; refused while its Title is empty or it is the last. */
  back(): void {
    if (this.stack.length < 2 || this.titleMissing) return;
    this.stack.pop();
    this.onChange();
  }

  private clearStack(): void {
    this.stack = [];
    this.titleMissing = false;
  }

  /** The Open Task `id` as last saved, whichever list shows it. */
  find(id: string): ListedTask | undefined {
    const isTask = (task: ListedTask) => task.id === id;
    return this.shown.find(isTask) ?? this.openTasks().find(isTask);
  }

  /** Every Open Task, Subtasks included. */
  private openTasks(): ListedTask[] {
    const { store } = this.files;
    return this.listed(store.tasks());
  }

  /**
   * Sync or another tab wrote or deleted Task files: reads them again. The
   * pending Closes, even ones made meanwhile, are committed, as they can't
   * outlive the store.
   */
  async syncDidChange(): Promise<void> {
    this.commit();
    await this.files.reload();
    clearTimeout(this.commitTimer);
    this.pendingCloses = [];
    this.reload();
    this.onChange();
  }

  /**
   * Reads the lists again if the day changed since they were last read, as `due` Queries and the
   * rows' dates depend on it. Call it when the page comes to front and at midnight.
   */
  dayMayHaveChanged(): void {
    if (new Date().toDateString() === this.listedOn) return;
    this.reload();
    this.onChange();
  }

  /** Quick Add for a new Task. In a Filter it starts with the Tags the Query requires, typed as Shortcuts, so that the Task stays there unless the user changes them. The caller frees it. */
  newQuickAdd(): TaskQuickAdd {
    const quickAdd = new TaskQuickAdd();
    const list = this.shownList;
    const tags = list.kind === "filter" ? this.files.store.requiredTags(list.id) : [];
    if (tags.length > 0) quickAdd.replace(0, 0, tags.map((t) => `@${t} `).join(""));
    return quickAdd;
  }

  /** Adds a Task. False, adding nothing, if the Title is empty or a Tag invalid. */
  add(title: string, extras: NewTask = {}): boolean {
    const { store } = this.files;
    const { description, priority = 4, tags = [], due } = extras;
    const create = () => store.create(title, priority, tags, due);
    if (!this.change(() => this.describe(create(), title, priority, tags, due, description)))
      return false;
    this.reload();
    this.onChange();
    return true;
  }

  /**
   * Saves a Task's Title, Description, Priority, Tags and Due date exactly as given, in
   * one write. The store trims the Title; an empty one keeps the saved one and
   * the rest is saved. An edit that changes nothing writes nothing. False,
   * saving nothing, if a Tag is invalid.
   */
  edit(task: ListedTask, { title, description, priority, tags, due }: TaskEdit): boolean {
    if (!tags.every(isValidTag)) return false;
    if (task.id === this.stack.at(-1)) this.titleMissing = title.trim() === "";
    const saved = due === undefined ? this.current(task).due : due;
    return this.apply(() =>
      this.files.store.edit(task.id, title, description, priority, tags, saved),
    );
  }

  /**
   * Sets only the Priority of a Task, as saved now (not as `task`, which may be
   * stale); writes nothing if it is the one saved. Leaves the edit stack alone,
   * so changing a Subtask from its row never disturbs its Parent's open form.
   */
  setPriority(task: ListedTask, priority: number): void {
    const saved = this.current(task);
    if (saved.priority === priority) return;
    this.apply(() =>
      this.files.store.edit(
        saved.id,
        saved.title,
        saved.description,
        priority,
        saved.tags,
        saved.due,
      ),
    );
  }

  /**
   * Adds `tag` to a Task, as saved now, or removes it if the Task has it; a new
   * Tag becomes known. Leaves the other fields and the edit stack alone, like
   * `setPriority`. False, saving nothing, if the Tag is invalid.
   */
  toggleTag(task: ListedTask, tag: string): boolean {
    if (!isValidTag(tag)) return false;
    const saved = this.current(task);
    const { store } = this.files;
    return this.apply(() => {
      if (saved.tags.includes(tag)) store.removeTag(saved.id, tag);
      else
        store.edit(
          saved.id,
          saved.title,
          saved.description,
          saved.priority,
          [...saved.tags, tag],
          saved.due,
        );
    });
  }

  /**
   * Commits the Shortcuts of Quick Add, the Title field of the edit view, to a
   * Task: its Title without them, a Priority Shortcut replacing `priority`, its
   * Tags added to `tags` (never removed), saved like `edit`. Returns the Task as
   * saved, or `undefined`, saving nothing, if only Shortcuts were typed or the
   * save failed.
   */
  commitQuickAdd(
    quickAdd: TaskQuickAdd,
    task: ListedTask,
    { description, priority, tags, due }: Omit<TaskEdit, "title">,
  ): ListedTask | undefined {
    const title = quickAdd.title();
    if (title === "") return undefined;
    const merged = [...tags, ...quickAdd.tags().filter((t) => !tags.includes(t))];
    const edit = {
      title,
      description,
      priority: quickAdd.priority() ?? priority,
      tags: merged,
      due: quickAddDue(quickAdd) ?? due,
    };
    return this.edit(task, edit) ? this.find(task.id) : undefined;
  }

  /** Adds a Subtask under `parent` and shows it. False, adding nothing, if the Title is empty or a Tag invalid. */
  addSubtask(title: string, parent: ListedTask, extras: NewTask = {}): boolean {
    const { description, priority = 4, tags = [], due } = extras;
    const create = () => this.files.store.createSubtask(parent.id, title, priority, tags, due);
    // A Subtask starts with its Parent's Tags too.
    const all = [...this.current(parent).tags, ...tags];
    return this.apply(() => this.describe(create(), title, priority, all, due, description));
  }

  /** Keeps a PNG, JPEG, GIF, WebP, MP4 or MOV beside the Tasks; its reference, or `undefined` for any other format. */
  addAttachment(bytes: Uint8Array): string | undefined {
    let reference: string | undefined;
    this.change(() => {
      reference = this.files.store.addAttachment(bytes);
    });
    return reference;
  }

  /**
   * Deletes those of the Attachments `references` that no Description shows any
   * more. A view calls it with the Attachments it started with or added, once it
   * has saved for the last time.
   */
  releaseAttachments(references: string[]): void {
    if (references.length > 0) this.change(() => this.files.store.releaseAttachments(references));
  }

  /** The bytes of the Attachment a reference names; `undefined` if there is none. */
  readAttachment(reference: string): Promise<Uint8Array | undefined> {
    return this.files.readAttachment(reference);
  }

  /** Gives the Task `id`, just created with `title`, `priority`, `tags` and `due`, its Description, if any. */
  private describe(
    id: string,
    title: string,
    priority: number,
    tags: string[],
    due: string | undefined,
    description = "",
  ): void {
    if (description.trim() !== "")
      this.files.store.edit(id, title, description, priority, tags, due);
  }

  /**
   * Moves a Task before `before` in the Group `group` of the Filter shown (none:
   * the Tasks without a Group), or, with none, to its end. Only that Group's
   * order changes. Its Parent stays. A Subtask passing a sibling also moves in its Subtask
   * order; otherwise only the Filter's own order changes. In a Sorted Filter, a
   * drop out of the Task's Priority group turns it Manual.
   */
  moveBefore(task: ListedTask, before: ListedTask | undefined, group?: string): void {
    const list = this.shownList;
    if (list.kind !== "filter") return;
    this.apply(() =>
      this.files.store.moveInFilter(list.id, group, task.id, before?.id, ...clientNow()),
    );
  }

  /**
   * Makes `task`, dropped onto `parent` in the Group `group` of the Filter shown,
   * a Subtask of `parent`, keeping its Tags; in Manual order it moves just below
   * `parent`'s Subtasks. Refused for `parent` being `task` or one of its Subtasks.
   */
  dropOnto(task: ListedTask, parent: ListedTask, group?: string): void {
    const list = this.shownList;
    if (list.kind !== "filter") return;
    this.apply(() =>
      this.files.store.makeSubtaskInFilter(list.id, group, task.id, parent.id, ...clientNow()),
    );
  }

  /**
   * Sorts a Filter by `key`, in `direction` if the key has one (else its
   * default). Manual keeps the order shown, a Sort key from Manual discards it.
   */
  setSort(filter: Filter, key: FilterSortKey, direction?: Direction): void {
    this.apply(() => this.files.store.setSort(filter.id, key, direction, ...clientNow()));
  }

  /** Creates a Filter at the end of the Filters list and shows it. False, creating nothing, if the Title is empty or the Query can't be read. */
  addFilter(title: string, query: string, groupBy = ""): boolean {
    return this.apply(() => {
      const created = this.files.store.createFilter(title, query, groupBy, ...clientNow());
      this.shownList = { kind: "filter", id: created.id };
      created.free();
    });
  }

  /** Changes a Filter's Title, Query and Group by (`@work @private`). False, changing nothing, if `addFilter` would refuse them. */
  editFilter(id: string, title: string, query: string, groupBy: string): boolean {
    return this.apply(() =>
      this.files.store.editFilter(id, title, query, groupBy, ...clientNow()).free(),
    );
  }

  /** Deletes a Filter; no Task changes. Shown, the Filters list shows instead. */
  deleteFilter(filter: Filter): void {
    this.apply(() => this.files.store.deleteFilter(filter.id));
  }

  /** Moves a Filter before `before` in the Filters list, or, with none, to its end. */
  moveFilter(filter: Filter, before: Filter | undefined): void {
    this.apply(() => this.files.store.moveFilter(filter.id, before?.id));
  }

  /** Why the Group-by `text` (`@work @private`) can't be saved; `undefined` if it can. Saves nothing. */
  checkGroupBy(text: string): string | undefined {
    return this.files.store.checkGroupBy(text) ?? undefined;
  }

  /** What is wrong with the Query `text`, or which Tags it names that don't exist; saves nothing. */
  checkQuery(text: string): QueryCheck {
    const found = this.files.store.checkQuery(text);
    const problem = found.problem && {
      position: found.problem.position,
      message: found.problem.message,
    };
    const unknown = found.unknown;
    found.problem?.free();
    found.free();
    return { problem, unknown };
  }

  /** `text` as a Query may be typed: lowercase, without characters neither a Tag nor the Query hold. */
  static allowedQueryText(text: string): string {
    return typedQuery(text);
  }

  /** The known Tags to suggest for the Tag being typed at the end of the Query `text`, as Quick Add does; none if it doesn't end in one. */
  suggestQueryTags(text: string): string[] {
    const word = unfinishedQueryTag(text);
    return word === undefined ? [] : this.suggestTags(word, []).matches;
  }

  /** The known Tags to suggest for the Tag being typed at the end of the Group-by `text`, leaving out those already listed; none if it doesn't end in one. */
  suggestGroupByTags(text: string): string[] {
    const word = unfinishedQueryTag(text);
    if (word === undefined) return [];
    const listed = text
      .slice(0, text.length - word.length - 1)
      .split(/\s+/)
      .map((tag) => tag.replace(/^@+/, ""))
      .filter((tag) => tag !== "");
    return this.suggestTags(word, listed).matches;
  }

  /** The Query `text` with the Tag being typed at its end completed to `tag`. */
  static completingQuery(text: string, tag: string): string {
    const word = unfinishedQueryTag(text) ?? "";
    return text.slice(0, text.length - word.length) + tag;
  }

  /**
   * Moves a Subtask before its sibling `before`, or, with none, after its last
   * sibling. Its Parent stays. False if refused: `before` is no sibling.
   */
  moveSubtask(task: ListedTask, before: ListedTask | undefined): boolean {
    return this.apply(() => this.files.store.moveSubtask(task.id, before?.id));
  }

  /**
   * Makes a Task Blocked by exactly the Tasks `ids`, in one write. False,
   * saving nothing, if one is refused, which `blockerCandidates` never offers.
   */
  setBlockedBy(task: ListedTask, ids: string[]): boolean {
    return this.apply(() => this.files.store.setBlockedBy(task.id, ids));
  }

  /** The Open Tasks `task` could be Blocked by (see the store). */
  blockerCandidates(task: ListedTask): ListedTask[] {
    return this.listed(this.files.store.blockerCandidates(task.id));
  }

  /**
   * Closes a Task with its Open Subtasks: they leave the lists and the edit
   * view's stack at once, but nothing is saved until `commit`, `revertWindow`
   * after the last Close.
   */
  close(task: ListedTask, closing: Closing): void {
    const closed = this.apply(() => {
      this.files.store.close(task.id);
      this.pendingCloses.push({ title: task.title, closing });
      const open = new Set(this.openTasks().map((t) => t.id));
      const stack = this.stack.filter((id) => open.has(id));
      if (stack.length < this.stack.length) {
        this.stack = stack;
        this.titleMissing = false;
      }
    });
    if (!closed) return;
    clearTimeout(this.commitTimer);
    this.commitTimer = setTimeout(() => this.commit(), this.revertWindow);
  }

  /** Takes every pending Close back, as if none happened. */
  revert(): void {
    clearTimeout(this.commitTimer);
    this.files.store.revert();
    this.pendingCloses = [];
    this.reload();
    this.onChange();
  }

  /** Saves the pending Closes. */
  commit(): void {
    clearTimeout(this.commitTimer);
    if (this.pendingCloses.length === 0) return;
    this.apply(() => {
      this.pendingCloses = [];
      this.files.store.commit();
    });
  }

  /**
   * What a Tag field offers for the typed `query`, leaving out the Tags the Task
   * has: known Tags starting with it, then containing it, and whether to offer Create.
   */
  suggestTags(query: string, leaveOut: string[]): { matches: string[]; create: boolean } {
    const found = this.files.store.suggestTags(query, leaveOut);
    const plain = { matches: found.matches, create: found.create };
    found.free();
    return plain;
  }

  /** Every known Tag with its Tag Color and Relevance, by Relevance. */
  get allTags(): Tag[] {
    return this.files.store.allTags().map((tag) => {
      const plain = { name: tag.name, color: tag.color ?? undefined, relevance: tag.relevance };
      tag.free();
      return plain;
    });
  }

  /** Gives a Tag its Tag Color (`#rrggbb`), or Default for `undefined`; open lists show it at once. */
  setTagColor(tag: string, color: string | undefined): void {
    this.apply(() => this.files.store.setTagColor(tag, color));
  }

  /** Resets a Tag's Relevance to 0, which puts it after the Tags used since. */
  resetTagRelevance(tag: string): void {
    this.apply(() => this.files.store.resetTagRelevance(tag));
  }

  /** Deletes a Tag: Removes it from every Task, Open or Closed, and forgets it and its Tag Color. */
  deleteTag(tag: string): void {
    this.onTagDeleted(tag);
    this.apply(() => this.files.store.deleteTag(tag));
  }

  /** Whether `renameTag` accepts `name` for `old`: a valid name that differs from `old`. */
  canRenameTag(old: string, name: string): boolean {
    return name !== old && isValidTag(name);
  }

  /** Whether renaming onto `name` merges into a Tag that exists already, which the user is asked first. */
  mergesTag(name: string): boolean {
    return this.allTags.some((tag) => tag.name === name);
  }

  /**
   * Renames a Tag on every Item, keeping its Tag Color and Relevance; onto an existing Tag it merges:
   * that Tag keeps its Tag Color and the Relevances add up. False, changing nothing, if `canRenameTag` refuses it.
   */
  renameTag(old: string, name: string): boolean {
    return (
      this.canRenameTag(old, name) &&
      this.apply(() => this.renameTagEverywhere(this.files.store, old, name))
    );
  }

  /** `text` without the characters a Tag can never contain. */
  static allowedTagText(text: string): string {
    return stripForbiddenTagCharacters(text);
  }

  /** Resolves once everything changed so far is saved (or has failed to be). */
  async saved(): Promise<void> {
    await this.saving;
  }

  /** `task` as last saved: the list is read after every change, a `task` held meanwhile is stale. */
  private current(task: ListedTask): ListedTask {
    return this.find(task.id) ?? task;
  }

  /** `change`, then the list and the views as it left them. False if the store refused it. */
  private apply(change: () => void): boolean {
    const done = this.change(change);
    this.reload();
    this.onChange();
    return done;
  }

  /** Runs `change` on the store, then saves what it did. False if the store refused it. */
  private change(change: () => void): boolean {
    try {
      change();
    } catch {
      return false;
    } finally {
      this.persist();
    }
    return true;
  }

  /** Saves what changed in the store, and what failed to be before; says why if that fails. */
  persist(): void {
    this.saving = this.files.save().then(
      (wrote) => {
        // Nothing to follow, nor to say about a write that failed before.
        if (!wrote) return;
        this.onSaved();
        if (this.failure === undefined) return;
        this.failure = undefined;
        this.onChange();
      },
      (error: unknown) => {
        this.failure = error instanceof Error ? error.message : "The Tasks could not be saved.";
        this.onChange();
      },
    );
  }

  /** Reads the list shown and the Filters again; a Filter that is gone shows the Filters list. */
  private reload(): void {
    const { store } = this.files;
    this.listedOn = new Date().toDateString();
    this.all = store.filters(...clientNow()).map((row) => {
      const filter = {
        id: row.id,
        title: row.title,
        query: row.query,
        sort: { key: row.sortKey, direction: row.sortDirection ?? undefined },
        groupBy: row.groupBy,
        matches: row.matches,
        error: row.error ?? undefined,
      };
      row.free();
      return filter;
    });
    const list = this.shownList;
    if (list.kind === "filter" && !this.all.some((f) => f.id === list.id)) {
      this.shownList = { kind: "filters" };
    }
    this.shownGroups = this.read(this.shownList);
    this.shown = this.shownGroups.flatMap((group) => group.tasks);
  }

  private read(list: TasksList): TaskGroup[] {
    const { store } = this.files;
    if (list.kind !== "filter") return [];
    const colors = new Map(this.allTags.map((tag) => [tag.name, tag.color]));
    return store.filterGroups(list.id, ...clientNow()).map((group) => {
      const tag = group.tag ?? undefined;
      const rows = group.takeTasks();
      group.free();
      return {
        tag,
        color: tag === undefined ? undefined : colors.get(tag),
        tasks: this.listed(rows),
      };
    });
  }

  /** The wasm `rows` as plain Tasks, freeing them. */
  private listed(rows: ReturnType<TaskFiles["store"]["tasks"]>): ListedTask[] {
    const tasks = rows.map((row) => {
      const tags = row.tags();
      const task = {
        id: row.id,
        title: row.title,
        priority: row.priority,
        due: row.due ?? undefined,
        description: row.description,
        tags: tags.map((tag) => tag.name),
        tagColors: Object.fromEntries(
          tags.filter((tag) => tag.color).map((tag) => [tag.name, tag.color!]),
        ),
        parent: row.parent ?? undefined,
        parentTitle: row.parentTitle ?? undefined,
        openSubtasks: row.openSubtasks,
        blocked: row.blocked,
        blockedBy: row.blockedBy().map((b) => {
          const blocker = { id: b.id, title: b.title };
          b.free();
          return blocker;
        }),
      };
      tags.forEach((tag) => tag.free());
      return task;
    });
    rows.forEach((row) => row.free());
    return tasks;
  }
}

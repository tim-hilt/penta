import { readFileSync } from "node:fs";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { Direction, FilterSortKey, TaskQuickAdd, loadCore, sortKeys } from "../core/Core";
import { MemoryStorage } from "../storage/MemoryStorage";
import { TaskFiles } from "./TaskFiles";
import { type ListedTask, TasksModel, quickAddDue } from "./TasksModel";

const generated = new URL("../../generated/", import.meta.url);
beforeAll(async () => {
  await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)));
});

let storage: MemoryStorage;
let files: TaskFiles;
let model: TasksModel;
beforeEach(async () => {
  storage = new MemoryStorage();
  files = await TaskFiles.open(storage);
  for (const [title, query] of [
    ["All Tasks", "*"],
    ["Active", "!@backlog"],
    ["Backlog", "@backlog"],
  ]) {
    files.store.createFilter(title, query, "", 0, 0);
  }
  await files.save();
  model = new TasksModel(files);
  model.list = { kind: "filter", id: model.filters[0].id };
});

/** Starts a Filters test from none: the others start with the Filters All Tasks, Active and Backlog. */
const deleteFilters = () => [...model.filters].forEach((filter) => model.deleteFilter(filter));

const titles = () => model.tasks.map((task) => task.title);
const first = () => model.tasks[0];

describe("the Tasks list", () => {
  it("starts on the Filters list, with no Tasks", async () => {
    const fresh = new TasksModel(await TaskFiles.open(storage));
    expect(fresh.list).toEqual({ kind: "filters" });
    expect(fresh.tasks).toEqual([]);
  });

  it("adds a Task with Priority 4 and no Tags", () => {
    expect(model.add("Buy milk")).toBe(true);
    expect(first()).toMatchObject({
      title: "Buy milk",
      priority: 4,
      description: "",
      tags: [],
    });
  });

  it("starts a new Task in a Filter with the Tags its Query requires as Shortcuts", () => {
    model.list = { kind: "filter", id: model.filters[2].id }; // @backlog
    const quickAdd = model.newQuickAdd();
    expect(quickAdd.text()).toBe("@backlog ");
    expect(quickAdd.tags()).toEqual(["backlog"]);
    quickAdd.free();
    model.list = { kind: "filter", id: model.filters[0].id }; // *
    const plain = model.newQuickAdd();
    expect(plain.text()).toBe("");
    plain.free();
  });

  it("adds a Task with a Description", () => {
    expect(model.add("Buy milk", { description: "Two litres" })).toBe(true);
    expect(first()).toMatchObject({
      title: "Buy milk",
      description: "Two litres",
    });
  });

  it("adds a Subtask with a Description", () => {
    model.add("Shop");
    expect(model.addSubtask("Milk", first(), { description: "Oat" })).toBe(true);
    expect(model.tasks[1]).toMatchObject({ title: "Milk", description: "Oat" });
  });

  it("adds a Task with the Title, Priority and Tags of Quick Add", () => {
    const quickAdd = new TaskQuickAdd();
    quickAdd.replace(0, 0, "Fix login p1 @bug @work/x ");
    const { title, tags } = { title: quickAdd.title(), tags: quickAdd.tags() };
    expect(model.add(title, { priority: quickAdd.priority(), tags })).toBe(true);
    quickAdd.free();
    expect(first()).toMatchObject({
      title: "Fix login",
      priority: 1,
      tags: ["bug", "work/x"],
    });
    expect(model.allTags.map((t) => t.name)).toEqual(["bug", "work/x"]);
  });

  it("saves a Description of Markdown unchanged", () => {
    const markdown = "# Plan\n\n- *one*\n  2. [two](https://example.com)\n```\nx **y**\n```";
    expect(model.add("Plan", { description: markdown })).toBe(true);
    expect(first().description).toBe(markdown);
  });

  it("adds a Subtask with the Priority and Tags of Quick Add, and a Description", () => {
    model.add("Shop");
    const quickAdd = new TaskQuickAdd();
    quickAdd.replace(0, 0, "p2 Milk @food ");
    const extras = {
      description: "Oat",
      priority: quickAdd.priority(),
      tags: quickAdd.tags(),
    };
    expect(model.addSubtask(quickAdd.title(), first(), extras)).toBe(true);
    quickAdd.free();
    expect(model.tasks[1]).toMatchObject({
      title: "Milk",
      description: "Oat",
      priority: 2,
      tags: ["food"],
    });
  });

  it("refuses a Title of only Shortcuts like an empty one", () => {
    const quickAdd = new TaskQuickAdd();
    quickAdd.replace(0, 0, "p1 @bug");
    expect(model.add(quickAdd.title(), { tags: quickAdd.tags() })).toBe(false);
    quickAdd.free();
    expect(model.tasks).toEqual([]);
  });

  it("refuses an empty Title and adds nothing", () => {
    expect(model.add("   ")).toBe(false);
    expect(model.tasks).toEqual([]);
  });

  it("edits Title, Description, Priority and Tags", () => {
    model.add("Buy milk");
    const task = first();
    const edited = model.edit(task, {
      title: "Buy oat milk",
      description: "Two litres",
      priority: 1,
      tags: ["home", "shop/food"],
    });
    expect(edited).toBe(true);
    expect(first()).toMatchObject({
      title: "Buy oat milk",
      description: "Two litres",
      priority: 1,
      tags: ["home", "shop/food"],
    });
  });

  it("saves a Due date and clears it with null; leaving it out keeps it", () => {
    model.add("Pay rent", { due: "2025-06-03" });
    expect(first().due).toBe("2025-06-03");

    model.edit(first(), { title: "Pay rent", description: "", priority: 1, tags: [] });
    model.setPriority(first(), 2);
    model.toggleTag(first(), "home");
    expect(first().due).toBe("2025-06-03");

    model.edit(first(), {
      title: "Pay rent",
      description: "",
      priority: 2,
      tags: [],
      due: "2025-06-04T14:00+02:00",
    });
    expect(first().due).toBe("2025-06-04T14:00+02:00");
    model.edit(first(), {
      title: "Pay rent",
      description: "",
      priority: 2,
      tags: ["home"],
      due: null,
    });
    expect(first().due).toBeUndefined();
  });

  it("refuses an impossible Due date", () => {
    expect(model.add("x", { due: "2025-02-30" })).toBe(false);
    expect(model.tasks).toEqual([]);
  });

  it("saves a Title with surrounding spaces trimmed", () => {
    model.add("t");
    model.edit(first(), { title: "  Spaced  ", description: "", priority: 4, tags: [] });
    expect(first().title).toBe("Spaced");
  });

  it("starts Quick Add from a saved Title with the Shortcut-like parts Ignored", () => {
    model.add("Call p1 @home");
    const quickAdd = TaskQuickAdd.fromTitle(first().title);
    expect(quickAdd.priority()).toBeUndefined();
    expect(quickAdd.tags()).toEqual([]);
    expect(quickAdd.title()).toBe(first().title);
    quickAdd.free();
  });

  it("commits Quick Add: Title without Shortcuts, Priority replaced, Tags added", () => {
    model.add("Buy milk");
    const quickAdd = TaskQuickAdd.fromTitle("Buy milk");
    quickAdd.replace(9, 9, " p1 @bug ");
    const saved = model.commitQuickAdd(quickAdd, first(), {
      description: "d",
      priority: 3,
      tags: ["home"],
    });
    quickAdd.free();
    expect(saved).toMatchObject({
      title: "Buy milk",
      description: "d",
      priority: 1,
      tags: ["home", "bug"],
    });
    expect(first()).toMatchObject(saved!);
  });

  it("commits a Due date Shortcut, replacing the saved Due date", () => {
    model.add("Buy milk", { due: "2020-01-01" });
    const quickAdd = TaskQuickAdd.fromTitle("Buy milk");
    quickAdd.replace(9, 9, " 2030-05-06 ");
    const saved = model.commitQuickAdd(quickAdd, first(), {
      description: "",
      priority: 4,
      tags: [],
    });
    quickAdd.free();
    expect(saved).toMatchObject({ title: "Buy milk", due: "2030-05-06" });
  });

  it("gives a Quick Add Due time the offset of its day across a daylight-saving change", () => {
    const zone = process.env.TZ;
    process.env.TZ = "Europe/Berlin";
    // Friday 28 March 2025, 10:00 in winter time (+01:00); Monday is in summer time (+02:00).
    vi.useFakeTimers({ now: new Date("2025-03-28T09:00:00Z"), toFake: ["Date"] });
    try {
      const quickAdd = new TaskQuickAdd();
      quickAdd.replace(0, 0, "Call mom mon 14:00 ");
      expect(quickAddDue(quickAdd)).toBe("2025-03-31T14:00+02:00");
      quickAdd.replace(0, 19, "x tom ");
      expect(quickAddDue(quickAdd)).toBe("2025-03-29");
      quickAdd.free();
    } finally {
      vi.useRealTimers();
      if (zone === undefined) delete process.env.TZ;
      else process.env.TZ = zone;
    }
  });

  it("commits with the Priority as it is when no Priority Shortcut is pending", () => {
    model.add("Buy milk");
    const quickAdd = TaskQuickAdd.fromTitle("Buy milk");
    quickAdd.replace(9, 9, " @bug ");
    const saved = model.commitQuickAdd(quickAdd, first(), {
      description: "",
      priority: 3,
      tags: [],
    });
    quickAdd.free();
    expect(saved).toMatchObject({ priority: 3, tags: ["bug"] });
  });

  it("lets the Priority control override a pending Priority Shortcut", () => {
    model.add("Buy milk");
    const quickAdd = TaskQuickAdd.fromTitle("Buy milk");
    quickAdd.replace(9, 9, " p1 ");
    quickAdd.ignorePriority();
    const saved = model.commitQuickAdd(quickAdd, first(), {
      description: "",
      priority: 2,
      tags: [],
    });
    quickAdd.free();
    expect(saved).toMatchObject({ title: "Buy milk p1", priority: 2 });
  });

  it("commits nothing if only Shortcuts are typed", () => {
    model.add("Buy milk");
    const quickAdd = TaskQuickAdd.fromTitle("");
    quickAdd.replace(0, 0, "p1 @bug");
    const saved = model.commitQuickAdd(quickAdd, first(), {
      description: "",
      priority: 3,
      tags: [],
    });
    quickAdd.free();
    expect(saved).toBeUndefined();
    expect(first()).toMatchObject({ title: "Buy milk", priority: 4, tags: [] });
  });

  it("removes the Tags an edit leaves out", () => {
    model.add("Buy milk");
    model.edit(first(), {
      title: "Buy milk",
      description: "",
      priority: 4,
      tags: ["a", "b"],
    });
    model.edit(first(), {
      title: "Buy milk",
      description: "",
      priority: 4,
      tags: ["b"],
    });
    expect(first().tags).toEqual(["b"]);
  });

  it("keeps the old Title and saves the rest if the Title is empty", () => {
    model.add("Buy milk");
    expect(
      model.edit(first(), {
        title: " ",
        description: "x",
        priority: 1,
        tags: ["a"],
      }),
    ).toBe(true);
    expect(first()).toMatchObject({
      title: "Buy milk",
      description: "x",
      priority: 1,
      tags: ["a"],
    });
  });

  it("saves nothing if a Tag is invalid", () => {
    model.add("Buy milk");
    expect(
      model.edit(first(), {
        title: "New",
        description: "x",
        priority: 1,
        tags: ["No!"],
      }),
    ).toBe(false);
    expect(first()).toMatchObject({
      title: "Buy milk",
      description: "",
      priority: 4,
    });
  });

  it("edits again from a stale Task, as an autosaving view does", () => {
    model.add("Buy milk");
    const stale = first();
    const edit = (tags: string[]) =>
      model.edit(stale, {
        title: "Buy milk",
        description: "",
        priority: 4,
        tags,
      });
    edit(["a"]);
    edit([]);
    expect(first().tags).toEqual([]);
  });

  it("suggests the known Tags that start with what is typed, then those containing it", () => {
    model.add("Buy milk");
    model.edit(first(), {
      title: "Buy milk",
      description: "",
      priority: 4,
      tags: ["home", "work"],
    });
    expect(model.suggestTags("h", [])).toEqual({
      matches: ["home"],
      create: true,
    });
    expect(model.suggestTags("", [])).toEqual({
      matches: ["home", "work"],
      create: false,
    });
    expect(model.suggestTags("o", [])).toEqual({
      matches: ["home", "work"],
      create: true,
    });
    expect(model.suggestTags("o", ["home"]).matches).toEqual(["work"]);
    expect(model.suggestTags("x", [])).toEqual({ matches: [], create: true });
    expect(model.suggestTags("X", []).create).toBe(false);
  });

  it("refuses the characters a Tag can't hold as they are typed", () => {
    expect(TasksModel.allowedTagText("Shop & go/2")).toBe("hopgo/2");
  });

  it("tells the views whenever the list changed", () => {
    let changes = 0;
    model.onChange = () => changes++;
    model.add("a");
    model.list = { kind: "filters" };
    model.list = { kind: "filter", id: model.filters[0].id };
    expect(changes).toBe(3);
  });

  it("saves every change to storage", async () => {
    model.add("Buy milk");
    model.edit(first(), {
      title: "Buy milk",
      description: "",
      priority: 2,
      tags: ["home"],
    });
    await model.saved();
    const reopened = new TasksModel(await TaskFiles.open(storage));
    reopened.list = { kind: "filter", id: reopened.filters[0].id };
    expect(reopened.tasks[0]).toMatchObject({
      title: "Buy milk",
      priority: 2,
      tags: ["home"],
    });
  });

  it("reports a failed save", async () => {
    storage.write = () => Promise.reject(new Error("full"));
    model.add("Buy milk");
    await model.saved();
    expect(model.failure).toBeDefined();
  });
});

describe("Done, Reject and Revert", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  const reopened = async () => {
    const again = new TasksModel(await TaskFiles.open(storage));
    again.list = { kind: "filter", id: again.filters[0].id };
    return again;
  };

  it("removes a Closed Task at once, with a toast", () => {
    model.add("a");
    model.close(first(), "done");
    expect(titles()).toEqual([]);
    expect(model.pendingCloses).toEqual([{ title: "a", closing: "done" }]);
  });

  it("saves a Close once the toast goes away", async () => {
    model.add("a");
    model.close(first(), "done");
    vi.advanceTimersByTime(5000);
    expect(titles()).toEqual([]);
    expect(model.pendingCloses).toEqual([]);
    vi.useRealTimers();
    await model.saved();
    expect((await reopened()).tasks).toEqual([]);
  });

  it("Reverts a Close, leaving no trace", async () => {
    model.add("a");
    model.close(first(), "rejected");
    model.revert();
    expect(titles()).toEqual(["a"]);
    expect(model.pendingCloses).toEqual([]);
    vi.advanceTimersByTime(10000);
    vi.useRealTimers();
    await model.saved();
    expect((await reopened()).tasks).toHaveLength(1);
  });

  it("piles Closes up, to Revert them together, and waits for the last", () => {
    for (const title of ["a", "b", "c"]) model.add(title);
    model.close(first(), "done");
    vi.advanceTimersByTime(4000);
    model.close(first(), "rejected");
    vi.advanceTimersByTime(4000);
    expect(titles()).toEqual(["c"]);
    expect(model.pendingCloses.map((c) => c.closing)).toEqual(["done", "rejected"]);
    model.revert();
    expect(titles()).toEqual(["a", "b", "c"]);
  });

  it("takes a Closed Task off the edit view's stack", () => {
    model.add("a");
    model.addSubtask("sub", first());
    const [a, sub] = model.tasks;
    model.openLinked(sub.id);
    model.open(a.id);
    model.close(sub, "done");
    expect([model.depth, model.editing?.id]).toEqual([1, a.id]);
  });

  it("commits a pending Close when asked, as when the page is hidden", async () => {
    model.add("a");
    model.close(first(), "done");
    model.commit();
    expect(titles()).toEqual([]);
    await model.saved();
    expect((await reopened()).tasks).toEqual([]);
  });

  it("tells the views when the toast changes", () => {
    model.add("a");
    let changes = 0;
    model.onChange = () => changes++;
    model.close(first(), "done");
    vi.advanceTimersByTime(5000);
    expect(changes).toBe(2);
  });
});

describe("Subtasks", () => {
  beforeEach(() => {
    model.add("parent");
    model.addSubtask("child", first());
  });

  it("lists a Subtask after its Parent, with the markers", () => {
    expect(model.tasks.map((t) => [t.title, t.parentTitle, t.openSubtasks])).toEqual([
      ["parent", undefined, 1],
      ["child", "parent", 0],
    ]);
  });

  it("shows both markers on a Task that is Parent and Subtask, and counts only Open Subtasks", () => {
    model.addSubtask("grandchild", model.tasks[1]);
    model.close(model.tasks[2], "done");
    model.commit();
    expect(model.tasks.map((t) => t.title)).toEqual(["parent", "child"]);
    expect(model.tasks[1]).toMatchObject({
      parentTitle: "parent",
      openSubtasks: 0,
    });
  });

  it("refuses an empty Subtask Title", () => {
    expect(model.addSubtask(" ", first())).toBe(false);
  });

  it("Closes the Subtasks with a Parent, and Reverts them together", () => {
    model.close(first(), "rejected");
    expect(titles()).toEqual([]);
    model.revert();
    expect(titles()).toEqual(["parent", "child"]);
  });

  it("drops a Closed Subtask from the list", () => {
    model.close(model.tasks[1], "done");
    expect(titles()).toEqual(["parent"]);
  });
});

describe("order and moving", () => {
  beforeEach(() => {
    for (const title of ["a", "b", "c"]) model.add(title);
  });
  const task = (title: string) => model.tasks.find((t) => t.title === title)!;

  it("moves a Task before a sibling", () => {
    model.moveBefore(task("c"), task("a"));
    expect(titles()).toEqual(["c", "a", "b"]);
  });

  it("moves a Task to the end of the top level", () => {
    model.moveBefore(task("a"), undefined);
    expect(titles()).toEqual(["b", "c", "a"]);
  });

  it("keeps a Subtask's Parent when it moves above it", () => {
    model.addSubtask("sub", task("a"));
    model.moveBefore(task("sub"), task("a"));
    expect(model.tasks.map((t) => [t.title, t.parentTitle])).toEqual([
      ["sub", "a"],
      ["a", undefined],
      ["b", undefined],
      ["c", undefined],
    ]);
  });

  it("makes a Task dropped on another its Subtask, just below it", () => {
    model.dropOnto(task("c"), task("a"));
    expect(model.tasks.map((t) => [t.title, t.parentTitle])).toEqual([
      ["a", undefined],
      ["c", "a"],
      ["b", undefined],
    ]);
  });

  it("refuses to make a Task a Subtask of its own Subtask", () => {
    model.addSubtask("sub", task("a"));
    model.dropOnto(task("a"), task("sub"));
    expect(task("a").parent).toBeUndefined();
  });

  it("keeps the order after reopening", async () => {
    model.moveBefore(task("c"), task("a"));
    await model.saved();
    expect(
      (await TaskFiles.open(storage)).store
        .filterGroups(model.filters[0].id, 0, 0)
        .flatMap((g) => g.tasks)
        .map((t) => t.title),
    ).toEqual(["c", "a", "b"]);
  });
});

describe("Blocked by", () => {
  beforeEach(() => {
    model.add("a");
    model.add("b");
  });
  const task = (title: string) => model.tasks.find((t) => t.title === title)!;

  it("marks a Task Blocked by another, listing the blocker", () => {
    expect(model.setBlockedBy(task("a"), [task("b").id])).toBe(true);
    expect(task("a").blocked).toBe(true);
    expect(task("a").blockedBy).toEqual([{ id: task("b").id, title: "b" }]);
  });

  it("removes a Blocked by", () => {
    model.setBlockedBy(task("a"), [task("b").id]);
    model.setBlockedBy(task("a"), []);
    expect(task("a")).toMatchObject({ blocked: false, blockedBy: [] });
  });

  it("refuses itself and a loop", () => {
    expect(model.setBlockedBy(task("a"), [task("a").id])).toBe(false);
    model.setBlockedBy(task("a"), [task("b").id]);
    expect(model.setBlockedBy(task("b"), [task("a").id])).toBe(false);
  });

  it("offers the Open Tasks it isn't Blocked by yet", () => {
    model.add("c");
    model.setBlockedBy(task("a"), [task("b").id]);
    expect(model.blockerCandidates(task("a")).map((t) => t.title)).toEqual(["c"]);
  });

  it("doesn't offer a Task that would make Tasks wait on each other", () => {
    model.setBlockedBy(task("b"), [task("a").id]);
    expect(model.blockerCandidates(task("a")).map((t) => t.title)).toEqual([]);
  });

  it("unblocks a Task once its blocker is Done", () => {
    model.setBlockedBy(task("a"), [task("b").id]);
    model.close(task("b"), "done");
    expect(task("a").blocked).toBe(false);
  });
});

describe("opening a Task by its id", () => {
  it("shows the list shown, with the Task to edit", () => {
    model.add("Later");
    const { id } = first();
    model.openLinked(id);
    expect(model.list).toEqual({ kind: "filter", id: model.filters[0].id });
    expect(model.editing?.id).toBe(id);
    model.openLinked(undefined);
    expect(model.editing).toBeUndefined();
  });

  it("shows the first Filter in order that holds the Task, over one that doesn't", () => {
    model.add("Later", { tags: ["backlog"] });
    const { id } = first();
    model.list = { kind: "filters" };
    model.openLinked(id);
    expect(model.list).toEqual({ kind: "filter", id: model.filters[0].id });
    model.list = { kind: "filter", id: model.filters[1].id }; // !@backlog
    model.openLinked(undefined);
    model.openLinked(id);
    expect(model.list).toEqual({ kind: "filter", id: model.filters[0].id });
    expect(model.editing?.id).toBe(id);
  });

  it("shows the Filters list for an unknown id", () => {
    model.add("Later");
    model.openLinked("unknown");
    expect(model.list).toEqual({ kind: "filters" });
    expect(model.editing).toBeUndefined();
  });

  it("opens no Closed Task", () => {
    model.add("Parent");
    model.addSubtask("Sub", first());
    const sub = model.tasks[1];
    model.close(sub, "done");
    model.commit();
    model.openLinked(sub.id);
    expect(model.editing).toBeUndefined();
  });

  it("tells its listener", () => {
    model.add("Now");
    let changes = 0;
    model.onChange = () => changes++;
    model.openLinked(first().id);
    expect(changes).toBe(1);
  });
});

describe("opening Blockers and Subtasks", () => {
  /** "Top" (opened) Blocked by "Mid", itself Blocked by "Low". */
  function chain() {
    model.add("Low");
    model.add("Mid");
    model.add("Top");
    const low = model.tasks.find((t) => t.title === "Low")!;
    const mid = model.tasks.find((t) => t.title === "Mid")!;
    const top = model.tasks.find((t) => t.title === "Top")!;
    model.setBlockedBy(top, [mid.id]);
    model.setBlockedBy(mid, [low.id]);
    return { low, mid, top };
  }

  it("pushes a Blocker on the stack, to any depth, and pops it with back", () => {
    const { low, mid, top } = chain();
    model.openLinked(top.id);
    expect(model.open(mid.id)).toBe(true);
    expect(model.open(low.id)).toBe(true);
    expect(model.depth).toBe(3);
    expect(model.editing?.id).toBe(low.id);
    model.back();
    expect(model.editing?.id).toBe(mid.id);
    model.back();
    model.back();
    expect(model.editing?.id).toBe(top.id);
  });

  it("refuses a Closed Blocker", () => {
    const { mid, top } = chain();
    model.openLinked(top.id);
    model.close(mid, "done");
    model.commit();
    expect(model.open(mid.id)).toBe(false);
    expect(model.depth).toBe(1);
  });

  it("refuses opening while the Title on top is empty, and popping", () => {
    const { low, mid, top } = chain();
    model.openLinked(top.id);
    model.open(mid.id);
    model.edit(model.editing!, {
      title: " ",
      description: "",
      priority: 4,
      tags: [],
    });
    expect(model.isLeavingBlocked).toBe(true);
    expect(model.open(low.id)).toBe(false);
    model.back();
    expect(model.editing?.id).toBe(mid.id);
    model.edit(model.editing!, {
      title: "Mid",
      description: "",
      priority: 4,
      tags: [],
    });
    expect(model.isLeavingBlocked).toBe(false);
    expect(model.open(low.id)).toBe(true);
  });

  it("shows the latest saved state after back", () => {
    const { mid, top } = chain();
    model.openLinked(top.id);
    model.open(mid.id);
    model.edit(model.editing!, {
      title: "Renamed",
      description: "",
      priority: 1,
      tags: [],
    });
    model.back();
    expect(model.editing?.blockedBy.map((b) => b.title)).toEqual(["Renamed"]);
  });

  it("pops to the Task below, or starts over for another one, when opened by id", () => {
    const { low, mid, top } = chain();
    model.openLinked(top.id);
    model.open(mid.id);
    model.openLinked(top.id);
    expect(model.depth).toBe(1);
    model.open(mid.id);
    model.openLinked(mid.id);
    expect(model.depth).toBe(2);
    model.openLinked(low.id);
    expect(model.depth).toBe(1);
    model.openLinked(undefined);
    expect(model.depth).toBe(0);
  });
});

describe("Subtasks of a Task", () => {
  it("lists the direct Subtasks in order, without Rejected ones", () => {
    model.add("Parent");
    const parent = first();
    model.addSubtask("One", parent);
    model.addSubtask("Two", parent);
    model.addSubtask("Gone", parent);
    model.close(
      model.tasks.find((t) => t.title === "Gone")!,
      "rejected",
    );
    model.commit();
    expect(model.subtasks(parent.id).map((t) => t.title)).toEqual(["One", "Two"]);
  });

  it("keeps the order of Subtasks added in a row", () => {
    model.add("Parent");
    const parent = first();
    for (const title of ["A", "B", "C", "D"]) model.addSubtask(title, parent);
    expect(model.subtasks(parent.id).map((t) => t.title)).toEqual(["A", "B", "C", "D"]);
  });

  it("is empty for a Task without Subtasks or an unknown one", () => {
    model.add("Alone");
    expect(model.subtasks(first().id)).toEqual([]);
    expect(model.subtasks("unknown")).toEqual([]);
  });

  describe("closed in the section", () => {
    let parent: ListedTask;
    const open = () => model.find(parent.id)!.openSubtasks;
    beforeEach(() => {
      model.add("Parent");
      parent = first();
      model.addSubtask("One", parent);
      model.addSubtask("Two", parent);
    });

    it("drops a Closed Subtask from the section and the counter; Revert takes it back", () => {
      model.close(model.subtasks(parent.id)[0], "done");
      expect(model.subtasks(parent.id).map((t) => t.title)).toEqual(["Two"]);
      expect(open()).toBe(1);
      model.revert();
      expect(model.subtasks(parent.id)).toHaveLength(2);
    });
  });

  describe("reordered", () => {
    let parent: ListedTask;
    const sub = (title: string) => model.subtasks(parent.id).find((t) => t.title === title)!;
    const sectionTitles = () => model.subtasks(parent.id).map((t) => t.title);
    beforeEach(() => {
      model.add("Parent");
      parent = first();
      for (const title of ["A", "B", "C"]) model.addSubtask(title, parent);
    });

    it("moves a Subtask before a sibling in the section", () => {
      expect(model.moveSubtask(sub("C"), sub("A"))).toBe(true);
      expect(sectionTitles()).toEqual(["C", "A", "B"]);
    });

    it("moves a Subtask to the end with no sibling given", () => {
      model.moveSubtask(sub("A"), undefined);
      expect(sectionTitles()).toEqual(["B", "C", "A"]);
    });

    it("refuses a move before a Task that is not a sibling", () => {
      expect(model.moveSubtask(sub("A"), parent)).toBe(false);
      expect(sectionTitles()).toEqual(["A", "B", "C"]);
    });
  });

  it("opens a Subtask over its Parent, and back returns", () => {
    model.add("Parent");
    const parent = first();
    model.addSubtask("Sub", parent);
    model.openLinked(parent.id);
    const [sub] = model.subtasks(parent.id);
    expect(model.open(sub.id)).toBe(true);
    expect(model.editing?.id).toBe(sub.id);
    model.back();
    expect(model.editing?.id).toBe(parent.id);
  });

  it("opens a Subtask's Parent on top, or goes back to it when it is just below", () => {
    model.add("Parent");
    const parent = first();
    model.addSubtask("Sub", parent);
    const [sub] = model.subtasks(parent.id);
    model.openLinked(sub.id);
    expect(model.open(parent.id)).toBe(true);
    expect(model.depth).toBe(2);
    expect(model.editing?.id).toBe(parent.id);
    expect(model.open(sub.id)).toBe(true);
    expect(model.depth).toBe(1);
    expect(model.editing?.id).toBe(sub.id);
  });
});

describe("Sync", () => {
  it("shows the Tasks Sync wrote, and none it deleted", async () => {
    model.add("Mine");
    await model.saved();
    const other = await TaskFiles.open(new MemoryStorage());
    other.store.create("Theirs", 4, [], undefined, undefined);
    const [path] = other.store
      .takeChanges()
      .filter((p) => p.startsWith("Tasks/") && p.endsWith(".md"));
    await storage.write(path, new TextEncoder().encode(other.store.file(path)));
    await model.syncDidChange();
    expect(titles().sort()).toEqual(["Mine", "Theirs"]);

    await storage.remove(path);
    await model.syncDidChange();
    expect(titles()).toEqual(["Mine"]);
  });

  it("keeps a pending Close", async () => {
    model.add("Now");
    model.close(first(), "done");
    await model.syncDidChange();
    expect(model.tasks).toEqual([]);
    expect(model.pendingCloses).toEqual([]);
    await model.saved();
    expect(titles()).toEqual([]);
  });

  it("commits a Close made while it read the files", async () => {
    model.add("Now");
    await model.saved();
    const syncing = model.syncDidChange();
    model.close(first(), "rejected");
    await syncing;
    expect(model.pendingCloses).toEqual([]);
    expect(model.tasks).toEqual([]);
  });

  it("tells when a change was saved", async () => {
    let saved = 0;
    files.onSaved = () => saved++;
    model.add("Now");
    await model.saved();
    expect(saved).toBe(1);
  });

  it("tells nothing when a change wrote nothing", async () => {
    model.add("Now");
    await model.saved();
    let saved = 0;
    files.onSaved = () => saved++;
    model.edit(first(), { title: "Now", description: "", priority: 4, tags: [] });
    await model.saved();
    expect(saved).toBe(0);
  });
});

describe("a save that failed", () => {
  it("is over, and told to Sync, once a reload after Sync wrote what was missing", async () => {
    let saved = 0;
    files.onSaved = () => saved++;
    const write = vi.spyOn(storage, "write").mockRejectedValue(new Error("full"));
    model.add("Kept");
    await model.saved();
    expect(model.failure).toBe("full");
    expect(saved).toBe(0);

    write.mockRestore();
    await model.syncDidChange();
    await model.saved();

    expect(saved).toBe(1);
    expect(model.failure).toBeUndefined();
  });
});

describe("Tags", () => {
  const tag = (name: string) => model.allTags.find((t) => t.name === name);

  beforeEach(() => {
    model.add("Buy milk");
    model.edit(first(), {
      title: "Buy milk",
      description: "",
      priority: 4,
      tags: ["work", "home"],
    });
  });

  it("lists every Tag alphabetically among equal Relevance, in Default", () => {
    expect(model.allTags).toEqual([
      { name: "home", color: undefined, relevance: 1 },
      { name: "work", color: undefined, relevance: 1 },
    ]);
  });

  it("lists the Tags by Relevance, and a reset puts one last", () => {
    model.add("Walk");
    model.edit(
      model.tasks.find((t) => t.title === "Walk")!,
      {
        title: "Walk",
        description: "",
        priority: 4,
        tags: ["work"],
      },
    );
    expect(model.allTags.map((t) => [t.name, t.relevance])).toEqual([
      ["work", 2],
      ["home", 1],
    ]);
    model.resetTagRelevance("work");
    expect(model.allTags.map((t) => t.name)).toEqual(["home", "work"]);
    expect(model.suggestTags("", []).matches).toEqual(["home", "work"]);
  });

  it("lists a Tag no Task carries any more", () => {
    model.edit(first(), {
      title: "Buy milk",
      description: "",
      priority: 4,
      tags: [],
    });
    expect(model.allTags.map((t) => t.name)).toEqual(["home", "work"]);
    expect(model.suggestTags("ho", []).matches).toEqual(["home"]);
  });

  it("sets a Tag Color, which the list's Tasks show at once", () => {
    const changed = vi.fn();
    model.onChange = changed;
    model.setTagColor("work", "#d0021b");
    expect(tag("work")?.color).toBe("#d0021b");
    expect(first().tags).toEqual(["work", "home"]);
    expect(first().tagColors).toEqual({ work: "#d0021b" });
    expect(changed).toHaveBeenCalled();
  });

  it("resets a Tag to Default", () => {
    model.setTagColor("work", "#d0021b");
    model.setTagColor("work", undefined);
    expect(tag("work")?.color).toBeUndefined();
    expect(first().tagColors).toEqual({});
  });

  it("deletes a Tag from every Task and forgets its Tag Color", async () => {
    model.addSubtask("Old", first());
    const old = model.tasks.find((t) => t.title === "Old")!;
    model.edit(old, {
      title: "Old",
      description: "",
      priority: 4,
      tags: ["work"],
    });
    const oldFile = async () => {
      await model.saved();
      return new TextDecoder().decode(await storage.read(`Tasks/${old.id}.md`));
    };
    expect(await oldFile()).toContain("  - work\n");
    model.setTagColor("work", "#d0021b");
    const changed = vi.fn();
    model.onChange = changed;
    model.deleteTag("work");
    expect(model.allTags.map((t) => t.name)).toEqual(["home"]);
    expect(first().tags).toEqual(["home"]);
    expect(await oldFile()).not.toContain("work");
    expect(changed).toHaveBeenCalled();
    model.edit(first(), {
      title: "Buy milk",
      description: "",
      priority: 4,
      tags: ["work"],
    });
    expect(tag("work")?.color).toBeUndefined();
  });

  it("renames a Tag on every Task, keeping its Tag Color", async () => {
    model.add("Buy milk");
    model.edit(first(), {
      title: "Buy milk",
      description: "",
      priority: 4,
      tags: ["wrok", "home"],
    });
    model.setTagColor("wrok", "#d0021b");
    const changed = vi.fn();
    model.onChange = changed;
    expect(model.renameTag("wrok", "job")).toBe(true);
    expect(first().tags).toEqual(["home", "job"]);
    const renamed = model.allTags.find((t) => t.name === "job");
    expect(renamed?.color).toBe("#d0021b");
    expect(model.allTags.some((t) => t.name === "wrok")).toBe(false);
    expect(changed).toHaveBeenCalled();
    await model.saved();
    const file = new TextDecoder().decode(await storage.read(`Tasks/${first().id}.md`));
    expect(file).toContain("  - job\n");
    expect(file).not.toContain("wrok");
  });

  it("merges a Tag renamed onto an existing one, keeping that Tag's Tag Color and adding the Relevances", () => {
    model.add("Buy milk");
    model.edit(first(), { title: "Buy milk", description: "", priority: 4, tags: ["a", "b"] });
    model.setTagColor("a", "#d0021b");
    model.setTagColor("b", "#00ff00");
    expect(model.mergesTag("b")).toBe(true);
    expect(model.mergesTag("c")).toBe(false);
    expect(model.renameTag("a", "b")).toBe(true);
    expect(first().tags).toEqual(["b"]);
    expect(model.allTags.filter((t) => t.name === "a")).toEqual([]);
    const merged = model.allTags.find((t) => t.name === "b");
    expect(merged?.color).toBe("#00ff00");
    expect(merged?.relevance).toBe(2);
  });

  it("refuses to rename a Tag to an invalid or unchanged name", () => {
    model.add("Buy milk");
    model.edit(first(), { title: "Buy milk", description: "", priority: 4, tags: ["a", "b"] });
    for (const name of ["", "a", "x y!"]) {
      expect(model.canRenameTag("a", name)).toBe(false);
      expect(model.renameTag("a", name)).toBe(false);
    }
    expect(first().tags).toEqual(["a", "b"]);
  });

  it("keeps a Tag Color after a reload from the saved files", async () => {
    model.setTagColor("work", "#d0021b");
    await model.saved();
    const reopened = new TasksModel(await TaskFiles.open(storage));
    expect(reopened.allTags.find((t) => t.name === "work")?.color).toBe("#d0021b");
  });
});

describe("Filters", () => {
  const filterTitles = () => model.filters.map((f) => f.title);
  const filter = (title: string) => model.filters.find((f) => f.title === title)!;

  // Tasks created in one second tie on `created`: the clock moves a second per read.
  beforeEach(() => {
    let now = Date.now();
    vi.spyOn(Date, "now").mockImplementation(() => (now += 1000));
    deleteFilters();
  });
  afterEach(() => vi.restoreAllMocks());

  it("starts with none, and shows the Filters list once chosen", () => {
    expect(model.filters).toEqual([]);
    model.list = { kind: "filters" };
    expect(model.list).toEqual({ kind: "filters" });
    expect(model.tasks).toEqual([]);
  });

  it("creates Filters at the end, refusing an empty Title and a Query that can't be read", () => {
    expect(model.addFilter("Work", "@work")).toBe(true);
    expect(model.addFilter("Home", "@home | @garden")).toBe(true);
    expect(model.addFilter("  ", "@home")).toBe(false);
    expect(model.addFilter("Bad", "@work &")).toBe(false);
    expect(filterTitles()).toEqual(["Work", "Home"]);
    expect(filter("Work")).toMatchObject({
      query: "@work",
      error: undefined,
    });
  });

  it("selects the Filter it created, and stays where it was when it refuses", () => {
    model.addFilter("Work", "@work");
    expect(model.list).toEqual({ kind: "filter", id: model.filters[0].id });
    model.list = { kind: "filters" };
    model.addFilter("Bad", "@work &");
    expect(model.list).toEqual({ kind: "filters" });
  });

  it("allows two Filters of one Title", () => {
    expect(model.addFilter("Work", "@a")).toBe(true);
    expect(model.addFilter("Work", "@b")).toBe(true);
    expect(model.filters).toHaveLength(2);
  });

  it("counts the Open Tasks each Filter matches, the Backlog included", () => {
    model.add("A", { tags: ["work"] });
    model.add("B", { tags: ["work", "home"] });
    model.add("C", { tags: ["work"] });
    model.addFilter("Work", "@work");
    model.addFilter("Only work", "@work & !@home");
    model.addFilter("None", "@nothing");
    expect(model.filters.map((f) => f.matches)).toEqual([3, 2, 0]);
    model.add("D", { tags: ["work"] });
    expect(filter("Work").matches).toBe(4);
  });

  it("gives a Task created in a Filter the Tags its Query requires", () => {
    model.addFilter("Work", "@work & !@review");
    model.addFilter("Either", "@a | @b");
    model.list = { kind: "filter", id: filter("Work").id };
    expect(model.add("A", { tags: ["x", "work"] })).toBe(true);
    expect([...model.tasks[0].tags].sort()).toEqual(["work", "x"]);
    model.list = { kind: "filter", id: filter("Either").id };
    model.add("B");
    model.addFilter("All", "*");
    model.list = { kind: "filter", id: filter("All").id };
    model.add("C");
    expect(model.tasks.map((t) => [t.title, t.tags.length])).toEqual([
      ["A", 2],
      ["B", 0],
      ["C", 0],
    ]);
  });

  it("edits the Title and Query, with the refusals of create", () => {
    model.addFilter("Work", "@work");
    const { id } = filter("Work");
    expect(model.editFilter(id, "Job", "@job", "")).toBe(true);
    expect(filter("Job")).toMatchObject({ id, query: "@job" });
    expect(model.editFilter(id, "", "@job", "")).toBe(false);
    expect(model.editFilter(id, "Job", "(@job", "")).toBe(false);
    expect(filter("Job").query).toBe("@job");
  });

  it("moves a Filter before another, or to the end", () => {
    for (const title of ["A", "B", "C"]) model.addFilter(title, "@x");
    model.moveFilter(filter("C"), filter("A"));
    expect(filterTitles()).toEqual(["C", "A", "B"]);
    model.moveFilter(filter("C"), undefined);
    expect(filterTitles()).toEqual(["A", "B", "C"]);
  });

  it("shows a Filter's Open Tasks, the Backlog's and Subtasks on their own, in the order of creation", () => {
    model.add("A", { tags: ["work"] });
    model.add("B");
    model.add("C", { tags: ["work"] });
    model.add("D", { tags: ["work"] });
    model.addFilter("Work", "@work");
    model.list = { kind: "filter", id: filter("Work").id };
    expect(titles()).toEqual(["A", "C", "D"]);
    model.addSubtask("Sub", model.tasks[0], { tags: ["work"] });
    expect(model.tasks.find((t) => t.title === "Sub")?.parentTitle).toBe("A");
  });

  it("closes and adds Tasks inside a Filter, which stays shown", () => {
    model.add("A", { tags: ["work"] });
    model.addFilter("Work", "@work");
    const list = { kind: "filter" as const, id: filter("Work").id };
    model.list = list;
    model.add("Plain", { tags: ["work"] });
    expect(model.list).toEqual(list);
    expect(titles()).toEqual(["A", "Plain"]);
    model.close(first(), "done");
    expect(titles()).toEqual(["Plain"]);
    expect(filter("Work").matches).toBe(1);
  });

  it("orders Tasks within a Filter only", () => {
    for (const title of ["A", "B", "C"]) model.add(title, { tags: ["work"] });
    model.addFilter("Work", "@work");
    model.list = { kind: "filter", id: filter("Work").id };
    model.moveBefore(model.tasks[2], model.tasks[0]);
    expect(titles()).toEqual(["C", "A", "B"]);
    model.addFilter("All", "*");
    model.list = { kind: "filter", id: filter("All").id };
    expect(titles()).toEqual(["A", "B", "C"]);
  });

  it("changes a Subtask's order in the sheet when it is dragged past a sibling in a Filter", () => {
    model.addFilter("Work", "@work");
    model.list = { kind: "filter", id: filter("Work").id };
    model.add("P", { tags: ["work"] });
    for (const title of ["x", "y"]) model.addSubtask(title, first());
    expect(titles()).toEqual(["P", "x", "y"]);
    model.moveBefore(model.tasks[2], model.tasks[1]);
    expect(titles()).toEqual(["P", "y", "x"]);
    expect(model.subtasks(first().id).map((t) => t.title)).toEqual(["y", "x"]);
  });

  describe("Due dates", () => {
    const day = (offset: number) => {
      const d = new Date(Date.now() + offset * 86_400_000);
      const two = (n: number) => String(n).padStart(2, "0");
      return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;
    };
    beforeEach(() => {
      model.add("late", { due: day(-1) });
      model.add("today", { due: day(0) });
      model.add("soon", { due: day(3) });
      model.add("never");
      model.add("backlog", { tags: ["backlog"] });
    });

    it("matches `due` in Queries by the client's day", () => {
      model.addFilter("Today", "(due<=today | !due) & !@backlog");
      model.addFilter("Later", "due>today");
      model.addFilter("One day", `due=${day(3)}`);
      model.list = { kind: "filter", id: filter("Today").id };
      expect(titles()).toEqual(["late", "today", "never"]);
      expect(filter("Today").matches).toBe(3);
      model.list = { kind: "filter", id: filter("Later").id };
      expect(titles()).toEqual(["soon"]);
      model.list = { kind: "filter", id: filter("One day").id };
      expect(titles()).toEqual(["soon"]);
    });

    it("lists again once the day changed", () => {
      vi.useFakeTimers({ now: new Date(), toFake: ["Date"] });
      try {
        model.addFilter("Today", "due=today");
        model.list = { kind: "filter", id: filter("Today").id };
        const changed = vi.fn();
        model.onChange = changed;
        model.dayMayHaveChanged();
        expect(changed).not.toHaveBeenCalled();
        vi.setSystemTime(Date.now() + 3 * 86_400_000);
        model.dayMayHaveChanged();
        expect(changed).toHaveBeenCalled();
        expect(titles()).toEqual(["soon"]);
      } finally {
        vi.useRealTimers();
      }
    });

    it("refuses a bad date in a Query", () => {
      expect(model.addFilter("Bad", "due<=2025-99-01")).toBe(false);
      expect(model.addFilter("Bad", "due<=soon")).toBe(false);
    });

    it("sorts by Due date, undated last in both Directions", () => {
      model.addFilter("All", "*");
      model.list = { kind: "filter", id: filter("All").id };
      model.setSort(filter("All"), FilterSortKey.Due);
      expect(titles()).toEqual(["late", "today", "soon", "never", "backlog"]);
      model.setSort(filter("All"), FilterSortKey.Due, Direction.Descending);
      expect(titles().slice(0, 3)).toEqual(["soon", "today", "late"]);
      expect(titles().slice(3).sort()).toEqual(["backlog", "never"]);
    });
  });

  describe("Sort", () => {
    beforeEach(() => {
      for (const [title, priority] of [
        ["low", 4],
        ["high", 1],
        ["mid", 2],
      ] as const)
        model.add(title, { priority, tags: ["work"] });
      model.addFilter("Work", "@work");
      model.list = { kind: "filter", id: filter("Work").id };
    });

    it("is Manual at first, and sorts by Priority in either Direction", () => {
      expect(filter("Work").sort).toEqual({
        key: FilterSortKey.Manual,
        direction: undefined,
      });
      expect(titles()).toEqual(["low", "high", "mid"]);
      model.setSort(filter("Work"), FilterSortKey.Priority);
      expect(filter("Work").sort).toEqual({
        key: FilterSortKey.Priority,
        direction: Direction.Ascending,
      });
      expect(titles()).toEqual(["high", "mid", "low"]);
      model.setSort(filter("Work"), FilterSortKey.Priority, Direction.Descending);
      expect(titles()).toEqual(["low", "mid", "high"]);
    });

    it("keeps the Direction when Priority is picked again, and the order shown for Manual", () => {
      model.setSort(filter("Work"), FilterSortKey.Priority, Direction.Descending);
      model.setSort(filter("Work"), FilterSortKey.Manual);
      expect(filter("Work").sort.direction).toBeUndefined();
      expect(titles()).toEqual(["low", "mid", "high"]);
    });

    it("turns Manual when a drag crosses Priority groups", () => {
      model.setSort(filter("Work"), FilterSortKey.Priority);
      model.moveBefore(model.tasks[2], model.tasks[0]);
      expect(filter("Work").sort.key).toBe(FilterSortKey.Manual);
      expect(titles()).toEqual(["low", "high", "mid"]);
    });

    it("lists the keys the core has, Manual first", () => {
      expect(sortKeys()).toEqual([FilterSortKey.Manual, FilterSortKey.Priority, FilterSortKey.Due]);
    });
  });

  it("keeps the Filter shown when a Task of it is opened, and leaves one that is Deleted", () => {
    model.add("A", { tags: ["work"] });
    model.addFilter("Work", "@work");
    const list = { kind: "filter" as const, id: filter("Work").id };
    model.list = list;
    model.openLinked(first().id);
    expect(model.list).toEqual(list);
    expect(model.editing?.title).toBe("A");
    model.openLinked(undefined);
    model.deleteFilter(filter("Work"));
    expect(model.list).toEqual({ kind: "filters" });
    expect(model.filters).toEqual([]);
    expect(titles()).toEqual([]);
  });

  it("Deletes a Filter after which every Task is as it was", () => {
    model.add("A", { tags: ["work"] });
    model.addFilter("Work", "@work");
    model.deleteFilter(filter("Work"));
    model.addFilter("All", "*");
    model.list = { kind: "filter", id: filter("All").id };
    expect(titles()).toEqual(["A"]);
    expect(first().tags).toEqual(["work"]);
  });

  it("saves Filters and their removal, and reads them again", async () => {
    model.addFilter("Work", "@work");
    model.addFilter("Home", "@home");
    await model.saved();
    expect((await storage.files("Filters")).map((f) => f.name)).toHaveLength(2);
    model.deleteFilter(filter("Home"));
    await model.saved();
    expect((await storage.files("Filters")).map((f) => f.name)).toHaveLength(1);
    const reopened = new TasksModel(await TaskFiles.open(storage));
    expect(reopened.filters.map((f) => f.title)).toEqual(["Work"]);
  });

  it("lists a Filter whose stored Query can't be read with its error, matching nothing", async () => {
    model.add("A", { tags: ["work"] });
    model.addFilter("Work", "@work");
    await model.saved();
    const [{ name }] = await storage.files("Filters");
    const path = `Filters/${name}`;
    const text = new TextDecoder().decode(await storage.read(path)).replace("@work", "@work &");
    await storage.write(path, new TextEncoder().encode(text));
    await model.syncDidChange();
    expect(filter("Work").error).toBeDefined();
    expect(filter("Work").matches).toBe(0);
    expect(model.editFilter(filter("Work").id, "Work", "@work", "")).toBe(true);
    expect(filter("Work").error).toBeUndefined();
  });

  it("follows Filters that Sync wrote", async () => {
    model.addFilter("Work", "@work");
    await model.saved();
    const [{ name }] = await storage.files("Filters");
    await storage.remove(`Filters/${name}`);
    await model.syncDidChange();
    expect(model.filters).toEqual([]);
  });
});

describe("a Query being typed", () => {
  beforeEach(() => {
    deleteFilters();
    model.add("A", { tags: ["work", "home"] });
  });

  it("reports why it can't be read, with the position, and what Tags it names are unknown", () => {
    expect(model.checkQuery("@a & (").problem).toEqual({
      position: 6,
      message: "Expected @tag, due, ! or (",
    });
    expect(model.checkQuery("@work | !@nope")).toEqual({
      problem: undefined,
      unknown: ["nope"],
    });
  });

  it("makes typed text lowercase and refuses what neither a Tag nor the Query holds", () => {
    expect(TasksModel.allowedQueryText("@Work & !(@Home)")).toBe("@work & !(@home)");
    expect(TasksModel.allowedQueryText("@wo,rk")).toBe("@work");
  });

  it("suggests the known Tags for the Tag being typed, and completes it", () => {
    expect(model.suggestQueryTags("@work & @h")).toEqual(["home"]);
    expect(model.suggestQueryTags("@work & ")).toEqual([]);
    expect(TasksModel.completingQuery("@work & @h", "home")).toBe("@work & @home");
  });

  it("takes Wildcards, suggesting nothing for them and marking those that fit no Tag", () => {
    model.add("B", { tags: ["work-backlog"] });
    expect(TasksModel.allowedQueryText("@*Backlog")).toBe("@*backlog");
    expect(model.suggestQueryTags("@*back")).toEqual([]);
    expect(model.checkQuery("@*backlog | @*nope*")).toEqual({
      problem: undefined,
      unknown: ["*nope*"],
    });
    model.addFilter("Backlogs", "@*backlog");
    expect(model.filters[0].matches).toBe(1);
  });

  it("leaves a Query naming a Tag as it is when the Tag is Deleted", () => {
    model.addFilter("Work", "!@work");
    model.deleteTag("work");
    expect(model.filters[0].query).toBe("!@work");
  });
});

describe("a Grouped Filter", () => {
  const groupsShown = () => model.groups.map((g) => [g.tag, g.tasks.map((t) => t.title)]);

  beforeEach(() => {
    deleteFilters();
    model.add("Loose");
    model.add("W", { tags: ["work"] });
    model.add("Both", { tags: ["work", "home"] });
    model.setTagColor("work", "#112233");
    model.addFilter("All", "*");
  });

  it("shows the Tasks without a Group first, then a Group per Tag with its Tag Color, empty ones too", () => {
    expect(model.addFilter("Grouped", "*", "@home @work")).toBe(true);
    model.list = {
      kind: "filter",
      id: model.filters.find((f) => f.title === "Grouped")!.id,
    };
    expect(model.groups.map((g) => [g.tag, g.color])).toEqual([
      [undefined, undefined],
      ["home", undefined],
      ["work", "#112233"],
    ]);
    expect(groupsShown()).toEqual([
      [undefined, ["Loose"]],
      ["home", ["Both"]],
      ["work", ["W", "Both"]],
    ]);
  });

  it("moves a Task in one Group only, leaving its place in other Groups", () => {
    model.add("H", { tags: ["home"] });
    model.addFilter("Grouped", "*", "@home @work");
    model.list = {
      kind: "filter",
      id: model.filters.find((f) => f.title === "Grouped")!.id,
    };
    const both = model.tasks.find((t) => t.title === "Both")!;
    const w = model.tasks.find((t) => t.title === "W")!;
    model.moveBefore(both, w, "work");
    expect(groupsShown()).toEqual([
      [undefined, ["Loose"]],
      ["home", ["Both", "H"]],
      ["work", ["Both", "W"]],
    ]);
  });

  it("is one Group without Group by", () => {
    model.list = { kind: "filter", id: model.filters[0].id };
    expect(groupsShown()).toEqual([[undefined, ["Loose", "W", "Both"]]]);
  });

  it("checks Group by without saving, and refuses an unknown Tag", () => {
    expect(model.checkGroupBy("@work @home")).toBeUndefined();
    expect(model.checkGroupBy("@nope")).toMatch(/nope/);
    expect(model.addFilter("Bad", "*", "@nope")).toBe(false);
    expect(model.filters.some((f) => f.title === "Bad")).toBe(false);
  });

  it("suggests Tags for Group by, leaving out those listed", () => {
    expect(model.suggestGroupByTags("@w")).toEqual(["work"]);
    expect(model.suggestGroupByTags("@work @")).toEqual(["home"]);
    expect(model.suggestGroupByTags("@work ")).toEqual([]);
  });

  it("edits Group by, clearing it with empty text", () => {
    const { id } = model.filters[0];
    expect(model.editFilter(id, "All", "*", "@work")).toBe(true);
    expect(model.filters.find((f) => f.id === id)!.groupBy).toBe("@work");
    expect(model.editFilter(id, "All", "*", "")).toBe(true);
    expect(model.filters.find((f) => f.id === id)!.groupBy).toBe("");
  });
});

describe("releasing Images", () => {
  const png = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 1, 2]);
  const kept = async (reference: string) =>
    (await storage.read(`Tasks/${reference}`)) !== undefined;
  const settle = () => model.syncDidChange(); // waits for the saves

  it("deletes the Images released that no Description shows, and keeps the others", async () => {
    const shown = model.addAttachment(png)!;
    const removed = model.addAttachment(png)!;
    const other = model.addAttachment(png)!;
    model.add("a", { description: `![](${shown})\n\n![](${removed})` });
    model.edit(first(), {
      title: "a",
      description: `![](${shown})`,
      priority: 4,
      tags: [],
    });
    model.releaseAttachments([shown, removed]);
    await settle();
    expect(await kept(shown)).toBe(true);
    expect(await kept(removed)).toBe(false);
    expect(await kept(other)).toBe(true);
  });

  it("refuses to add what is no picture it keeps", () => {
    expect(model.addAttachment(new Uint8Array([1, 2, 3]))).toBeUndefined();
  });
});

describe("setPriority", () => {
  it("sets only the Priority, as saved now", () => {
    model.add("T", { description: "Body", priority: 3, tags: ["work"] });
    const stale = first();
    model.edit(stale, { title: "T2", description: "Body", priority: 3, tags: ["work", "home"] });
    model.setPriority(stale, 1);
    expect(model.find(stale.id)).toMatchObject({
      title: "T2",
      description: "Body",
      priority: 1,
      tags: ["work", "home"],
    });
  });

  it("writes nothing when the Priority is unchanged", async () => {
    model.add("T", { priority: 2 });
    await model.saved();
    const saves = vi.fn();
    files.onSaved = saves;
    model.setPriority(first(), 2);
    await model.saved();
    expect(saves).not.toHaveBeenCalled();
    model.setPriority(first(), 1);
    await model.saved();
    expect(saves).toHaveBeenCalledOnce();
  });

  it("moves the row in a Sorted Filter", () => {
    for (const [title, priority] of [
      ["a", 1],
      ["b", 2],
      ["c", 3],
    ] as const)
      model.add(title, { priority, tags: ["work"] });
    model.addFilter("Work", "@work");
    const work = model.filters.find((f) => f.title === "Work")!;
    model.list = { kind: "filter", id: work.id };
    model.setSort(work, FilterSortKey.Priority);
    expect(titles()).toEqual(["a", "b", "c"]);
    model.setPriority(
      model.tasks.find((t) => t.title === "a")!,
      4,
    );
    expect(titles()).toEqual(["b", "c", "a"]);
  });

  it("changes a Subtask while the Parent's dialog is open, leaving the dialog's state alone", () => {
    model.add("Parent");
    const parent = first();
    model.addSubtask("Sub", parent);
    model.openLinked(parent.id);
    model.edit(parent, { title: "", description: "", priority: 4, tags: [] });
    expect(model.isLeavingBlocked).toBe(true);
    const [sub] = model.subtasks(parent.id);
    model.setPriority(sub, 1);
    expect(model.subtasks(parent.id)[0].priority).toBe(1);
    expect(model.isLeavingBlocked).toBe(true);
    expect(model.depth).toBe(1);
    expect(model.editing?.id).toBe(parent.id);
  });
});

describe("toggleTag", () => {
  it("adds a missing Tag and removes a present one, keeping the other fields, as saved now", () => {
    model.add("T", { description: "Body", priority: 3, tags: ["work"] });
    const stale = first();
    model.edit(stale, { title: "T2", description: "Body", priority: 2, tags: ["work"] });
    expect(model.toggleTag(stale, "home")).toBe(true);
    expect(model.find(stale.id)).toMatchObject({
      title: "T2",
      description: "Body",
      priority: 2,
      tags: ["work", "home"],
    });
    expect(model.toggleTag(stale, "work")).toBe(true);
    expect(model.find(stale.id)?.tags).toEqual(["home"]);
  });

  it("makes a new Tag known", () => {
    model.add("T");
    model.toggleTag(first(), "fresh");
    expect(model.allTags.map((t) => t.name)).toContain("fresh");
  });

  it("refuses an invalid Tag, saving nothing", async () => {
    model.add("T");
    await model.saved();
    const saves = vi.fn();
    files.onSaved = saves;
    expect(model.toggleTag(first(), "No Good!")).toBe(false);
    await model.saved();
    expect(saves).not.toHaveBeenCalled();
    expect(first().tags).toEqual([]);
  });

  it("writes once per toggle", async () => {
    model.add("T");
    await model.saved();
    const saves = vi.fn();
    files.onSaved = saves;
    model.toggleTag(first(), "a");
    await model.saved();
    expect(saves).toHaveBeenCalledOnce();
  });

  it("removes a Task from a Filter whose Query it no longer matches", () => {
    model.add("a", { tags: ["work"] });
    model.add("b", { tags: ["work"] });
    model.addFilter("Work", "@work");
    model.list = { kind: "filter", id: model.filters.find((f) => f.title === "Work")!.id };
    model.toggleTag(
      model.tasks.find((t) => t.title === "a")!,
      "work",
    );
    expect(titles()).toEqual(["b"]);
  });

  it("moves a Task to its new Groups in a Grouped Filter", () => {
    deleteFilters();
    model.add("a", { tags: ["x"] });
    model.add("other", { tags: ["y"] });
    model.addFilter("Grouped", "*", "@x @y");
    model.list = { kind: "filter", id: model.filters.find((f) => f.title === "Grouped")!.id };
    const where = () => model.groups.map((g) => [g.tag, g.tasks.map((t) => t.title)]);
    expect(where()).toEqual([
      [undefined, []],
      ["x", ["a"]],
      ["y", ["other"]],
    ]);
    model.toggleTag(first(), "x");
    model.toggleTag(first(), "y");
    expect(where()).toEqual([
      [undefined, []],
      ["x", []],
      ["y", ["a", "other"]],
    ]);
  });

  it("changes a Subtask while the Parent's dialog is open, leaving the dialog's state alone", () => {
    model.add("Parent");
    const parent = first();
    model.addSubtask("Sub", parent);
    model.openLinked(parent.id);
    model.edit(parent, { title: "", description: "", priority: 4, tags: [] });
    expect(model.isLeavingBlocked).toBe(true);
    const [sub] = model.subtasks(parent.id);
    model.toggleTag(sub, "work");
    expect(model.subtasks(parent.id)[0].tags).toEqual(["work"]);
    expect(model.isLeavingBlocked).toBe(true);
    expect(model.depth).toBe(1);
    expect(model.editing?.id).toBe(parent.id);
  });
});

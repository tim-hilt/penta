import { readFileSync } from "node:fs";
import { beforeAll, beforeEach, describe, expect, it } from "vitest";
import { loadCore } from "../core/Core";
import { BookmarkFiles } from "../bookmarks/BookmarkFiles";
import { NoteFiles } from "../notes/NoteFiles";
import { MemoryStorage } from "../storage/MemoryStorage";
import { TaskFiles } from "../tasks/TaskFiles";
import { CommandMenuModel, type Host, type Row } from "./CommandMenuModel";

const generated = new URL("../../generated/", import.meta.url);
beforeAll(async () => {
  await loadCore(readFileSync(new URL("pkm_web_bg.wasm", generated)));
});

let tasks: TaskFiles;
let notes: NoteFiles;
let bookmarks: BookmarkFiles;
/** What the Commands did, as `[name, ...arguments]`. */
let done: unknown[][];
/** Whether the Host can add a Task. */
let canAdd: boolean;
let clipboard: string;
let menu: CommandMenuModel;
/** Resolves the pause between two slices of the scan, one at a time. */
let pauses: (() => void)[];

beforeEach(async () => {
  const storage = new MemoryStorage();
  tasks = await TaskFiles.open(storage);
  notes = await NoteFiles.open(storage);
  bookmarks = await BookmarkFiles.open(storage);
  done = [];
  canAdd = true;
  clipboard = "";
  pauses = [];
  menu = new CommandMenuModel(
    {
      stores: () => ({ tasks: tasks.store, notes: notes.store, bookmarks: bookmarks.store }),
      drawings: () => [{ id: "drawingidaaa", name: "Tea sketch", changed: "2024-01-01T00:00:00Z" }],
      context: () => "notes",
      clipboard: () => Promise.resolve(clipboard),
    },
    {
      openItem: (context, id) => done.push(["openItem", context, id]),
      addTask: (task) => {
        done.push(["addTask", task]);
        return canAdd;
      },
      openNewTaskSheet: () => done.push(["openNewTaskSheet"]),
      newNote: (title) => done.push(["newNote", title]),
      newDrawing: (name) => done.push(["newDrawing", name]),
      saveBookmark: (address) => {
        done.push(["saveBookmark", address]);
        return Promise.resolve();
      },
      goTo: (context) => done.push(["goTo", context]),
      openSettings: () => done.push(["openSettings"]),
      confirm: (message) => done.push(["confirm", message]),
    } satisfies Host,
    () => new Promise((resolve) => pauses.push(resolve)),
  );
});

/** Types `text` into the field, as the user does. */
function type(text: string): void {
  menu.quickAdd.replace(0, menu.quickAdd.text().length, text);
  menu.refresh();
}

/** The labels of the Command rows and the IDs of the Item rows. */
function shown(rows: Row[] = menu.rows): string[] {
  return rows.map((row) => (row.kind === "item" ? row.id : row.label));
}

/** Lets the scan run one slice. */
async function slice(): Promise<void> {
  pauses.shift()!();
  await Promise.resolve();
}

function addNote(title: string, body: string): string {
  const note = notes.store.create([]);
  const id = note.id;
  note.free();
  notes.store.edit(id, title, body).free();
  return id;
}

describe("the Command Menu", () => {
  it("opens empty and closes", () => {
    menu.open();
    expect(menu.isOpen).toBe(true);
    expect(menu.query).toBe("");
    expect(shown()).toEqual(["New Note"]);
    menu.toggle();
    expect(menu.isOpen).toBe(false);
  });

  it("shows name matches at once and adds text matches as the scan goes on", async () => {
    const byBody = addNote("Other", "a cup of tea");
    menu.open();
    type("tea");
    expect(shown()).toEqual(["drawingidaaa"]);
    await slice();
    expect(shown()).toEqual(["drawingidaaa", byBody]);
    expect(menu.rows[1]).toMatchObject({ snippet: "a cup of tea", matchStart: 9, matchEnd: 12 });
  });

  it("never shows rows of an older query for a newer one", async () => {
    addNote("Other", "a cup of tea");
    menu.open();
    type("tea");
    const stale = pauses.shift()!;
    type("zzz");
    stale();
    await Promise.resolve();
    expect(shown()).toEqual([]);
    expect(menu.query).toBe("zzz");
  });

  it("selects the first row, moves within the rows and opens the selected one", () => {
    const first = addNote("Tea one", "");
    menu.open();
    type("tea");
    expect(menu.selected).toBe(0);
    menu.move(5);
    expect(menu.selected).toBe(menu.rows.length - 1);
    menu.move(-9);
    expect(menu.selected).toBe(0);
    menu.run();
    expect(done).toEqual([["openItem", "notes", first]]);
    expect(menu.isOpen).toBe(false);
  });

  describe("Commands", () => {
    it("run a Go to Context and Settings, and close the menu", () => {
      menu.open();
      type("go to book");
      menu.run();
      expect(done).toEqual([["goTo", "bookmarks"]]);
      expect(menu.isOpen).toBe(false);
      menu.open();
      type("settings");
      menu.run();
      expect(done.at(-1)).toEqual(["openSettings"]);
    });

    it("run New Note and New Drawing with the typed text", () => {
      menu.open();
      type("new note");
      menu.run();
      menu.open();
      type("new drawing");
      menu.run();
      expect(done).toEqual([
        ["newNote", "new note"],
        ["newDrawing", "new drawing"],
      ]);
    });

    it("run Save Bookmark with the typed Address, normalised", () => {
      menu.open();
      type("https://Example.com/a?utm_source=x");
      expect(shown()[0]).toBe("Save Bookmark");
      menu.run();
      expect(done).toEqual([["saveBookmark", "https://example.com/a"]]);
    });

    it("offer Save Bookmark with the clipboard's Address", async () => {
      clipboard = "https://clip.test/p";
      menu.open();
      await Promise.resolve();
      type("save");
      menu.run();
      expect(done).toEqual([["saveBookmark", "https://clip.test/p"]]);
    });

    it("run New Task: adds the typed text with its Priority and Tags and confirms", () => {
      menu.open();
      type("Buy milk p1 @home");
      menu.addTask();
      expect(done).toEqual([
        ["addTask", { title: "Buy milk", priority: 1, tags: ["home"] }],
        ["confirm", "Task added"],
      ]);
      expect(menu.isOpen).toBe(false);
    });

    it("add the typed text as a Task whatever row is selected", () => {
      addNote("Buy a cow", "");
      menu.open();
      type("buy");
      expect(shown()).toHaveLength(1);
      menu.addTask();
      expect(done[0]).toEqual(["addTask", { title: "buy", priority: undefined, tags: [] }]);
    });

    it("offer New Task '<text>' when nothing matches, and Return adds it", () => {
      menu.open();
      type("Call mum");
      expect(shown()).toEqual(["New Task 'Call mum'"]);
      menu.run();
      expect(done[0]).toEqual(["addTask", { title: "Call mum", priority: undefined, tags: [] }]);
    });

    it("stay open and confirm nothing when the Task could not be added", () => {
      canAdd = false;
      menu.open();
      type("Buy milk");
      menu.addTask();
      expect(done).toEqual([["addTask", { title: "Buy milk", priority: undefined, tags: [] }]]);
      expect(menu.isOpen).toBe(true);
    });

    it("open the New Task sheet for a Task without a Title", () => {
      menu.open();
      type("");
      menu.addTask();
      expect(done).toEqual([["openNewTaskSheet"]]);
      menu.open();
      type("p1 @home");
      menu.addTask();
      expect(done.at(-1)).toEqual(["openNewTaskSheet"]);
    });

    it("do not search for Shortcuts", async () => {
      const id = addNote("Buy milk", "");
      menu.open();
      type("milk p1 @home");
      expect(shown()).toEqual([id]);
    });
  });
});

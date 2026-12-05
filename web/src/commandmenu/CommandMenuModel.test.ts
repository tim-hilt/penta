import { readFileSync } from "node:fs";
import { beforeAll, beforeEach, describe, expect, it } from "vitest";
import { loadCore } from "../core/Core";
import { BookmarkFiles } from "../bookmarks/BookmarkFiles";
import { NoteFiles } from "../notes/NoteFiles";
import { MemoryStorage } from "../storage/MemoryStorage";
import { TaskFiles } from "../tasks/TaskFiles";
import { CommandMenuModel, type Host, type Row } from "./CommandMenuModel";
import type { ItemRef } from "./RecentItems";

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
/** What the browser and the app can do with Disk Files. */
let diskFiles: { canKeep: boolean; drawingOpen: boolean };
let menu: CommandMenuModel;
/** The Items opened last, as the app keeps them. */
let recent: ItemRef[];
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
  diskFiles = { canKeep: true, drawingOpen: false };
  pauses = [];
  recent = [];
  menu = new CommandMenuModel(
    {
      stores: () => ({ tasks: tasks.store, notes: notes.store, bookmarks: bookmarks.store }),
      drawings: () => [{ id: "drawingidaaa", name: "Tea sketch", changed: "2024-01-01T00:00:00Z" }],
      context: () => "notes",
      look: () => ({
        themes: [
          { id: "excalidraw", name: "Excalidraw" },
          { id: "midnight", name: "Midnight" },
        ],
        theme: "excalidraw",
        appearance: "system",
      }),
      clipboard: () => Promise.resolve(clipboard),
      recent: () => recent,
      diskFiles: () => diskFiles,
    },
    {
      openItem: (context, id, match) =>
        done.push(
          match === undefined ? ["openItem", context, id] : ["openItem", context, id, match],
        ),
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
      diskFile: (command) => done.push(["diskFile", command]),
      goTo: (context) => done.push(["goTo", context]),
      openSettings: () => done.push(["openSettings"]),
      openFilter: (id) => done.push(["openFilter", id]),
      previewLook: (look) => done.push(["previewLook", look]),
      keepLook: (look) => done.push(["keepLook", look]),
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

function addNote(title: string, body: string, tags: string[] = []): string {
  const note = notes.store.create(tags);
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

  it("opens a Note found by its Body at the match as it is written there", async () => {
    const id = addNote("Other", "a cup of TEA");
    menu.open();
    type("tea");
    await slice();
    menu.run(menu.rows.findIndex((row) => row.kind === "item" && row.id === id));
    expect(done).toEqual([["openItem", "notes", id, "TEA"]]);
  });

  it("opens a Note found by its Title without a match", () => {
    const id = addNote("Tea", "");
    menu.open();
    type("tea");
    menu.run(menu.rows.findIndex((row) => row.kind === "item" && row.id === id));
    expect(done).toEqual([["openItem", "notes", id]]);
  });

  it("narrows the results by the Tags typed, and lists a Tag alone", () => {
    const work = addNote("Tea work", "", ["work"]);
    addNote("Tea home", "", ["home"]);
    menu.open();
    type("tea @work");
    expect(shown().filter((r) => r === work)).toEqual([work]);
    expect(menu.rows.filter((r) => r.kind === "item")).toHaveLength(1);
    type("@work");
    expect(menu.rows.filter((r) => r.kind === "item").map((r) => r.id)).toEqual([work]);
  });

  it("lists the recently opened Items for an empty field, after the creation Command", () => {
    const first = addNote("First", "");
    const second = addNote("Second", "");
    recent = [
      { context: "notes", id: second },
      { context: "notes", id: first },
    ];
    menu.open();
    expect(shown()).toEqual(["New Note", second, first]);
    type("first");
    expect(shown()).toEqual([first]);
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

    it("run New Task, New Note and New Drawing found by name without the name as text", () => {
      menu.open();
      type("new");
      expect(shown()).toEqual(["New Task", "New Note", "New Drawing"]);
      menu.run(0);
      menu.open();
      type("new");
      menu.run(1);
      menu.open();
      type("new");
      menu.run(2);
      expect(done).toEqual([["openNewTaskSheet"], ["newNote", ""], ["newDrawing", ""]]);
    });

    it("offer New Note and New Drawing with the typed text when nothing matches", () => {
      menu.open();
      type("Budget 2025");
      expect(shown()).toEqual([
        "New Task 'Budget 2025'",
        "New Note 'Budget 2025'",
        "New Drawing 'Budget 2025'",
      ]);
      menu.run(1);
      menu.open();
      type("Budget 2025");
      menu.run(2);
      expect(done).toEqual([
        ["newNote", "Budget 2025"],
        ["newDrawing", "Budget 2025"],
      ]);
    });

    it("run the Disk File Commands where the browser and the open Drawing allow them", () => {
      const labels = (query: string) => {
        menu.open();
        type(query);
        return shown().filter((label) => label.endsWith("…"));
      };
      expect(labels("open")).toEqual(["Open…"]);
      expect(labels("import")).toEqual(["Import…"]);
      diskFiles = { canKeep: true, drawingOpen: true };
      expect(labels("save")).toEqual(["Save As…", "Save a Copy…"]);
      diskFiles = { canKeep: false, drawingOpen: true };
      expect(labels("save")).toEqual(["Save a Copy…"]);
      expect(labels("open")).toEqual([]);

      diskFiles = { canKeep: true, drawingOpen: true };
      for (const name of ["Open", "Import", "Save As", "Save a Copy"]) {
        menu.open();
        type(name);
        menu.run(
          menu.rows.findIndex((row) => row.kind === "command" && row.label.startsWith(name)),
        );
      }
      expect(done).toEqual([
        ["diskFile", "open"],
        ["diskFile", "import"],
        ["diskFile", "save-as"],
        ["diskFile", "save-copy"],
      ]);
      expect(menu.isOpen).toBe(false);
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
      expect(shown()[0]).toBe("New Task 'Call mum'");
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

    it("do not search for Priority Shortcuts", async () => {
      const id = addNote("Buy milk", "", ["home"]);
      menu.open();
      type("milk p1 @home");
      expect(shown()).toEqual([id]);
    });
  });

  describe("Filters, Themes and Appearances", () => {
    const midnight = { kind: "theme", id: "midnight" };

    it("run a Filter Command by its Title", () => {
      const filter = tasks.store.createFilter("Weekly review", "@work", "");
      menu.open();
      type("review");
      expect(shown()).toEqual(["Weekly review"]);
      menu.run();
      expect(done).toEqual([["openFilter", filter.id]]);
      expect(menu.isOpen).toBe(false);
    });

    it("mark the current Theme and Appearance", () => {
      menu.open();
      type("excal");
      expect(menu.rows[0]).toMatchObject({ label: "Excalidraw", current: true });
      type("midn");
      expect(menu.rows[0]).toMatchObject({ label: "Midnight", current: false });
      type("appearance");
      expect(menu.rows.map((r) => r.kind === "command" && r.current)).toEqual([true, false, false]);
    });

    it("preview a Theme while its row is selected, and never keep it by that", () => {
      menu.open();
      type("midnight");
      expect(done).toEqual([["previewLook", midnight]]);
      expect(done.some(([name]) => name === "keepLook")).toBe(false);
    });

    it("preview an Appearance as it is selected, and revert moving away", () => {
      menu.open();
      type("appearance: d");
      expect(done.at(-1)).toEqual(["previewLook", { kind: "appearance", choice: "dark" }]);
      type("settings");
      expect(done.at(-1)).toEqual(["previewLook", undefined]);
    });

    it("keep the previewed look when run, without a revert", () => {
      menu.open();
      type("midnight");
      done.length = 0;
      menu.run();
      expect(done).toEqual([["keepLook", midnight]]);
      expect(menu.isOpen).toBe(false);
    });

    it("revert the preview when closed", () => {
      menu.open();
      type("midnight");
      menu.close();
      expect(done.at(-1)).toEqual(["previewLook", undefined]);
      expect(done.some(([name]) => name === "keepLook")).toBe(false);
    });

    it("revert the preview when the arrow keys move the selection off it", () => {
      menu.open();
      type("m");
      const index = menu.rows.findIndex((r) => r.kind === "command" && r.label === "Midnight");
      expect(index).toBe(2);
      menu.move(2);
      expect(done.at(-1)).toEqual(["previewLook", midnight]);
      menu.move(-2);
      expect(done.at(-1)).toEqual(["previewLook", undefined]);
    });

    it("on touch preview at the first tap and keep at the second on the same row", () => {
      menu.open();
      type("m");
      const index = menu.rows.findIndex((r) => r.kind === "command" && r.label === "Midnight");
      expect(index).toBe(2);
      menu.tap(index);
      expect(done.at(-1)).toEqual(["previewLook", midnight]);
      expect(menu.isOpen).toBe(true);
      menu.tap(index);
      expect(done.at(-1)).toEqual(["keepLook", midnight]);
      expect(menu.isOpen).toBe(false);
    });

    it("on touch revert when closed after the first tap only", () => {
      menu.open();
      type("m");
      menu.tap(2);
      expect(done.at(-1)).toEqual(["previewLook", midnight]);
      menu.close();
      expect(done.at(-1)).toEqual(["previewLook", undefined]);
    });

    it("on touch run other rows at the first tap", () => {
      menu.open();
      type("settings");
      menu.tap(0);
      expect(done.at(-1)).toEqual(["openSettings"]);
    });
  });
});

import { readFileSync } from "node:fs";
import { beforeAll, beforeEach, describe, expect, it } from "vitest";
import { loadCore } from "../core/Core";
import { BookmarkFiles } from "../bookmarks/BookmarkFiles";
import { NoteFiles } from "../notes/NoteFiles";
import { MemoryStorage } from "../storage/MemoryStorage";
import { TaskFiles } from "../tasks/TaskFiles";
import { CommandMenuModel, type ItemContext } from "./CommandMenuModel";

const generated = new URL("../../generated/", import.meta.url);
beforeAll(async () => {
  await loadCore(readFileSync(new URL("pkm_web_bg.wasm", generated)));
});

let tasks: TaskFiles;
let notes: NoteFiles;
let bookmarks: BookmarkFiles;
let opened: [ItemContext, string][];
let menu: CommandMenuModel;
/** Resolves the pause between two slices of the scan, one at a time. */
let pauses: (() => void)[];

beforeEach(async () => {
  const storage = new MemoryStorage();
  tasks = await TaskFiles.open(storage);
  notes = await NoteFiles.open(storage);
  bookmarks = await BookmarkFiles.open(storage);
  opened = [];
  pauses = [];
  menu = new CommandMenuModel(
    {
      stores: () => ({ tasks: tasks.store, notes: notes.store, bookmarks: bookmarks.store }),
      drawings: () => [{ id: "drawingidaaa", name: "Tea sketch", changed: "2024-01-01T00:00:00Z" }],
      context: () => "notes",
    },
    (context, id) => opened.push([context, id]),
    () => new Promise((resolve) => pauses.push(resolve)),
  );
});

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
    expect(menu.rows).toEqual([]);
    menu.toggle();
    expect(menu.isOpen).toBe(false);
  });

  it("shows name matches at once and adds text matches as the scan goes on", async () => {
    const byBody = addNote("Other", "a cup of tea");
    menu.open();
    menu.type("tea");
    expect(menu.rows.map((row) => row.context)).toEqual(["drawings"]);
    await slice();
    expect(menu.rows.map((row) => [row.context, row.id])).toEqual([
      ["drawings", "drawingidaaa"],
      ["notes", byBody],
    ]);
    expect(menu.rows[1]).toMatchObject({ snippet: "a cup of tea", matchStart: 9, matchEnd: 12 });
  });

  it("never shows rows of an older query for a newer one", async () => {
    addNote("Other", "a cup of tea");
    menu.open();
    menu.type("tea");
    const stale = pauses.shift()!;
    menu.type("zzz");
    stale();
    await Promise.resolve();
    expect(menu.rows).toEqual([]);
    expect(menu.query).toBe("zzz");
  });

  it("selects the first row, moves within the rows and opens the selected one", () => {
    const first = addNote("Tea one", "");
    menu.open();
    menu.type("tea");
    expect(menu.selected).toBe(0);
    menu.move(5);
    expect(menu.selected).toBe(menu.rows.length - 1);
    menu.move(-9);
    expect(menu.selected).toBe(0);
    menu.run();
    expect(opened).toEqual([["notes", first]]);
    expect(menu.isOpen).toBe(false);
  });
});

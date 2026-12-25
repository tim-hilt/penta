import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { BookmarkFiles } from "../bookmarks/BookmarkFiles";
import { extractDetails, Images, loadCore } from "../core/Core";
import { NoteFiles } from "../notes/NoteFiles";
import { TaskFiles } from "../tasks/TaskFiles";
import { FullStorage } from "./FullStorage";

const generated = new URL("../../generated/", import.meta.url);
beforeAll(async () => {
  await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)));
});

const taskTitles = (files: TaskFiles) =>
  files.store.tasks().map((row) => {
    const { title } = row;
    row.free();
    return title;
  });

const tagsFile = async (storage: FullStorage) =>
  new TextDecoder().decode(await storage.read("Tags/tags.json"));

describe("a write that failed", () => {
  it("is tried again by the next save, of Tasks, Notes and Bookmarks", async () => {
    const storage = new FullStorage();
    const tasks = await TaskFiles.open(storage);
    const notes = await NoteFiles.open(storage);
    const bookmarks = await BookmarkFiles.open(storage);
    storage.full = true;
    tasks.store.create("Task", 4, []);
    notes.store.create([]).free();
    const address = "https://example.com/";
    bookmarks.store
      .save(address, extractDetails("", address), "Example", [], undefined, new Images())
      .free();
    for (const files of [tasks, notes, bookmarks]) await expect(files.save()).rejects.toThrow();

    storage.full = false;
    for (const files of [tasks, notes, bookmarks]) expect(await files.save()).toBe(true);

    expect(await storage.files("Tasks")).toHaveLength(1);
    expect(await storage.files("Notes")).toHaveLength(1);
    expect(await storage.files("Bookmarks")).not.toHaveLength(0);
    expect(await tasks.save()).toBe(false);
  });

  it("is told to Sync once it goes through", async () => {
    const storage = new FullStorage();
    const notes = await NoteFiles.open(storage);
    let told = 0;
    notes.onSaved = () => told++;
    storage.full = true;
    notes.store.create([]).free();
    await expect(notes.save()).rejects.toThrow();
    expect(told).toBe(0);

    storage.full = false;
    await notes.save();
    expect(told).toBe(1);
  });

  it("does not hold back removals, which can make room", async () => {
    const storage = new FullStorage();
    const files = await TaskFiles.open(storage);
    const filter = files.store.createFilter("Deleted", "*", "", 0, 0);
    await files.save();

    storage.full = true;
    files.store.create("Waiting", 4, []);
    await expect(files.save()).rejects.toThrow();
    files.store.deleteFilter(filter.id);
    filter.free();
    await expect(files.save()).rejects.toThrow();

    expect(await storage.files("Filters")).toHaveLength(0);
  });

  it("survives a reload", async () => {
    const storage = new FullStorage();
    const files = await TaskFiles.open(storage);
    storage.full = true;
    files.store.create("Kept", 4, []);
    await expect(files.save()).rejects.toThrow();

    await files.reload();
    expect(taskTitles(files)).toEqual(["Kept"]);

    storage.full = false;
    await files.save();
    expect(taskTitles(await TaskFiles.open(storage))).toEqual(["Kept"]);
  });

  it("of the shared Tags file does not undo what another Context wrote since", async () => {
    const storage = new FullStorage();
    const tasks = await TaskFiles.open(storage);
    const notes = await NoteFiles.open(storage);
    storage.full = true;
    tasks.store.create("Task", 4, ["fromtask"]);
    await expect(tasks.save()).rejects.toThrow();

    storage.full = false;
    await notes.refreshTags();
    notes.store.create(["fromnote"]).free();
    await notes.save();
    await tasks.save();

    expect(await tagsFile(storage)).toContain("fromtask");
    expect(await tagsFile(storage)).toContain("fromnote");
  });
});

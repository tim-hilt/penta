import { readFileSync } from "node:fs";
import { beforeAll, beforeEach, describe, expect, it } from "vitest";
import { BookmarkFiles } from "../bookmarks/BookmarkFiles";
import { extractDetails, Images, loadCore } from "../core/Core";
import { NoteFiles } from "../notes/NoteFiles";
import { TaskFiles } from "../tasks/TaskFiles";
import type { StoredFile } from "./FileStorage";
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
    for (const files of [tasks, notes, bookmarks]) await files.save();

    expect(await storage.files("Tasks")).toHaveLength(1);
    expect(await storage.files("Notes")).toHaveLength(1);
    expect(await storage.files("Bookmarks")).not.toHaveLength(0);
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

/** Tells which files were read whole. */
class ReadCountingStorage extends FullStorage {
  readPaths: string[] = [];
  /** Runs after a file was read, before the reader has its bytes. */
  onRead: (path: string) => void | Promise<void> = () => {};

  override async file(path: string): Promise<StoredFile | undefined> {
    const file = await super.file(path);
    if (!file) return undefined;
    const bytes = async () => {
      const read = await file.bytes();
      this.readPaths.push(path);
      await this.onRead(path);
      return read;
    };
    return { ...file, bytes };
  }
}

const encode = (text: string) => new TextEncoder().encode(text);

const noteTitles = (files: NoteFiles) =>
  files.store.notes().map((row) => {
    const { title } = row;
    row.free();
    return title;
  });

/** Adds a Note titled `title` and saves it; its path. */
async function addNote(files: NoteFiles, title: string): Promise<string> {
  const note = files.store.create([]);
  const { id } = note;
  note.free();
  files.store.edit(id, title, "").free();
  await files.save();
  return `Notes/${id}.md`;
}

describe("a reload", () => {
  let storage: ReadCountingStorage;
  let files: NoteFiles;
  let paths: string[];
  /** Writes another Title into the file at `path`, as Sync does. */
  const syncWrites = async (path: string, from: string, to: string) => {
    const text = new TextDecoder().decode(await storage.read(path));
    await storage.write(path, encode(text.replace(from, to)));
    storage.readPaths = [];
  };

  beforeEach(async () => {
    storage = new ReadCountingStorage();
    files = await NoteFiles.open(storage);
    paths = [];
    for (const title of ["One", "Two", "Three"]) paths.push(await addNote(files, title));
    storage.readPaths = [];
  });

  it("reads nothing if only the store itself wrote", async () => {
    await files.reload();
    expect(storage.readPaths).toEqual([]);
  });

  it("reads nothing again that opening read", async () => {
    const opened = await NoteFiles.open(storage);
    expect(storage.readPaths.toSorted()).toEqual(paths.toSorted());
    await opened.reload();
    expect(storage.readPaths).toHaveLength(3);
  });

  it("reads just the file that changed, once", async () => {
    await syncWrites(paths[1], "Two", "Zwei");
    await files.reload();
    await files.reload();
    expect(storage.readPaths).toEqual([paths[1]]);
    expect(noteTitles(files).toSorted()).toEqual(["One", "Three", "Zwei"]);
  });

  it("lets go of a deleted file without reading or saving any", async () => {
    let told = 0;
    files.onSaved = () => told++;
    await storage.remove(paths[0]);
    await files.reload();
    await files.save();
    expect(noteTitles(files).toSorted()).toEqual(["Three", "Two"]);
    expect(storage.readPaths).toEqual([]);
    expect(told).toBe(0);
  });

  it("leaves a change that could not be saved, even of a file Sync wrote", async () => {
    storage.full = true;
    const id = paths[0].slice("Notes/".length, -".md".length);
    files.store.edit(id, "Mine", "").free();
    await expect(files.save()).rejects.toThrow();
    storage.full = false;
    await syncWrites(paths[0], "One", "Theirs");
    storage.full = true;

    await files.reload();
    expect(noteTitles(files)).toContain("Mine");

    storage.full = false;
    await files.save();
    expect(noteTitles(await NoteFiles.open(storage))).toContain("Mine");
  });

  it("does not undo a change saved while the file was read", async () => {
    await syncWrites(paths[0], "One", "Theirs");
    const id = paths[0].slice("Notes/".length, -".md".length);
    storage.onRead = async () => {
      storage.onRead = () => {};
      files.store.edit(id, "Mine", "").free();
      await files.save();
    };
    await files.reload();
    expect(noteTitles(files)).toContain("Mine");
    await files.reload();
    expect(noteTitles(files)).toContain("Mine");
  });

  it("does not bring back a Note Deleted while its file was read", async () => {
    await syncWrites(paths[0], "One", "Theirs");
    const id = paths[0].slice("Notes/".length, -".md".length);
    storage.onRead = async () => {
      storage.onRead = () => {};
      files.store.delete(id);
      await files.save();
    };
    await files.reload();
    expect(noteTitles(files).toSorted()).toEqual(["Three", "Two"]);
  });

  it("keeps a Note added while the files were read", async () => {
    await syncWrites(paths[0], "One", "Theirs");
    storage.onRead = async () => {
      storage.onRead = () => {};
      await addNote(files, "New");
    };
    await files.reload();
    expect(noteTitles(files).toSorted()).toEqual(["New", "Theirs", "Three", "Two"]);
  });

  it("finds a write that came while the file was read with the next one", async () => {
    await syncWrites(paths[0], "One", "Theirs");
    storage.onRead = async () => {
      storage.onRead = () => {};
      await syncWrites(paths[0], "Theirs", "Later");
    };
    await files.reload();
    await files.reload();
    expect(noteTitles(files)).toContain("Later");
  });
});

it("opening reads several files at a time, but not all at once", async () => {
  const storage = new ReadCountingStorage();
  const files = await NoteFiles.open(storage);
  for (let i = 0; i < 100; i++) files.store.create([]).free();
  await files.save();
  let reading = 0;
  let most = 0;
  storage.onRead = async () => {
    most = Math.max(most, ++reading);
    await new Promise((resolve) => setTimeout(resolve));
    reading--;
  };
  expect(noteTitles(await NoteFiles.open(storage))).toHaveLength(100);
  expect(most).toBeGreaterThan(1);
  expect(most).toBeLessThan(100);
});

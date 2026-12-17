import { readFileSync } from "node:fs";
import { beforeAll, expect, it } from "vitest";
import { BookmarkFiles } from "../bookmarks/BookmarkFiles";
import { BookmarksModel } from "../bookmarks/BookmarksModel";
import { PageDownloader } from "../bookmarks/PageDownloader";
import { loadCore } from "../core/Core";
import { NoteFiles } from "../notes/NoteFiles";
import { NotesModel } from "../notes/NotesModel";
import { MemoryStorage } from "../storage/MemoryStorage";
import { renameInAllContexts } from "./RenameTag";
import { TaskFiles } from "./TaskFiles";
import { TasksModel } from "./TasksModel";

beforeAll(async () => {
  await loadCore(readFileSync(new URL("../../generated/penta_web_bg.wasm", import.meta.url)));
});

it("one Rename puts the new name on the Tasks, Notes and Bookmarks in the place of the old", async () => {
  const storage = new MemoryStorage();
  const taskFiles = await TaskFiles.open(storage);
  const filter = taskFiles.store.createFilter("All Tasks", "*", "", 0, 0);
  const tasks = new TasksModel(taskFiles);
  tasks.list = { kind: "filter", id: filter.id };
  const notes = new NotesModel(await NoteFiles.open(storage));
  const offline = new PageDownloader(() => Promise.reject(new TypeError("offline")));
  const bookmarks = new BookmarksModel(await BookmarkFiles.open(storage), offline, () => []);
  tasks.renameTagEverywhere = renameInAllContexts(notes, bookmarks);

  tasks.add("Buy milk");
  tasks.edit(tasks.tasks[0]!, {
    title: "Buy milk",
    description: "",
    priority: 4,
    tags: ["wrok", "home"],
  });
  notes.add();
  const note = notes.openId!;
  notes.save(note, "N", "");
  await notes.setTags(note, ["home", "wrok"]);
  const draft = await bookmarks.prepare("https://example.com/post");
  if (draft.kind !== "draft") throw new Error(draft.kind);
  const bookmark = await bookmarks.save(draft.draft, "", ["wrok"], false);
  notes.tagFilter = "wrok";
  bookmarks.tagFilter = "wrok";

  expect(tasks.renameTag("wrok", "work")).toBe(true);

  expect(tasks.tasks[0]!.tags).toEqual(["work", "home"]);
  expect(notes.note(note)?.tags).toEqual(["home", "work"]);
  expect(bookmarks.all.find((b) => b.id === bookmark.id)?.tags).toEqual(["work"]);
  expect([notes.tagFilter, bookmarks.tagFilter]).toEqual(["work", "work"]);
  expect(bookmarks.shown.map((b) => b.id)).toEqual([bookmark.id]);
});

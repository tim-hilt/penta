import { bridgeHandle, renameTag } from "../core/Core";
import type { BookmarksModel } from "../bookmarks/BookmarksModel";
import type { NotesModel } from "../notes/NotesModel";
import type { TasksModel } from "./TasksModel";

/** What `TasksModel.renameTagEverywhere` does once the Notes and Bookmarks are there too: one core call across the three stores. */
export function renameInAllContexts(
  notes: NotesModel,
  bookmarks: BookmarksModel,
): TasksModel["renameTagEverywhere"] {
  return (tasks, old, name) =>
    notes.renameTag(old, name, (noteStore) =>
      bookmarks.renameTag(old, name, (bookmarkStore) =>
        renameTag(tasks, bridgeHandle(noteStore), bridgeHandle(bookmarkStore), old, name),
      ),
    );
}

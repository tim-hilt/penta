import { TaskStore, tasksFolder, tasksTextFiles } from "../core/Core";
import type { FileStorage } from "../storage/FileStorage";
import { StoreFiles, type StoreKind } from "../storage/StoreFiles";

const TASKS: StoreKind<TaskStore> = {
  create: () => new TaskStore(),
  textFiles: tasksTextFiles,
  folder: tasksFolder,
};

/** The Tasks, the Tags, the Filters and the Attachments beside the Tasks, kept in the Origin Private File System. */
export class TaskFiles extends StoreFiles<TaskStore> {
  static async open(storage: FileStorage): Promise<TaskFiles> {
    const files = new TaskFiles(TASKS, storage);
    await files.reload();
    return files;
  }
}

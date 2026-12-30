import { TaskStore } from "../core/Core";
import type { FileStorage } from "../storage/FileStorage";
import { StoreFiles, kindOf } from "../storage/StoreFiles";

/** The Tasks, the Tags, the Filters and the Attachments beside the Tasks, kept in the Origin Private File System. */
export class TaskFiles extends StoreFiles<TaskStore> {
  static async open(storage: FileStorage): Promise<TaskFiles> {
    const files = new TaskFiles(kindOf(TaskStore), storage);
    await files.reload();
    return files;
  }
}

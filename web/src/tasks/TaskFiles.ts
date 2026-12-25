import { TaskStore } from "../core/Core";
import type { FileStorage } from "../storage/FileStorage";
import { StoreFiles } from "../storage/StoreFiles";
import { type SavedFiles, UnsavedFiles } from "../storage/UnsavedFiles";

const decode = (bytes: Uint8Array) => new TextDecoder().decode(bytes);

/** What an Image's reference looks like: no way out of the Tasks folder. */
const imageName = /^[a-z0-9]+\.(png|jpg|gif|webp)$/;

/**
 * The Tasks, kept in the Origin Private File System. The core's store works on
 * files in memory; this opens it from what is saved and saves what it
 * changed: the Task files, the Tags (`Tags/tags.json`) and the Filters
 * (`Filters/<id>.md`), and the Attachments beside the Tasks; a file the store removed is removed.
 */
export class TaskFiles extends StoreFiles<TaskStore> {
  static async open(storage: FileStorage): Promise<TaskFiles> {
    const files = UnsavedFiles.of(storage);
    return new TaskFiles(await load(files), files, load);
  }

  /** The bytes of the Attachment `reference` names: from the store if it was added meanwhile, else from storage. */
  async readAttachment(reference: string): Promise<Uint8Array | undefined> {
    try {
      return this.store.readAttachment(reference);
    } catch {
      return imageName.test(reference)
        ? this.files.read(`${TaskStore.folder()}/${reference}`)
        : undefined;
    }
  }

  protected override beforeReload(store: TaskStore): void {
    store.commit();
  }
}

/** A store opened on the Task files, the Tags and the Filters. */
async function load(files: SavedFiles): Promise<TaskStore> {
  const folder = TaskStore.folder();
  const paths: string[] = [];
  const texts: string[] = [];
  const take = async (folder: string, wanted: (name: string) => boolean) => {
    for (const name of await files.names(folder)) {
      const bytes = wanted(name) ? await files.read(`${folder}/${name}`) : undefined;
      if (!bytes) continue;
      paths.push(`${folder}/${name}`);
      texts.push(decode(bytes));
    }
  };
  await take(folder, (name) => name.endsWith(".md"));
  await take("Tags", (name) => name === "tags.json");
  await take(TaskStore.filtersFolder(), (name) => name.endsWith(".md"));
  return new TaskStore(paths, texts);
}

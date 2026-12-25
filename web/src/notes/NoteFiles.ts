import { NoteStore } from "../core/Core";
import type { FileStorage } from "../storage/FileStorage";
import { StoreFiles } from "../storage/StoreFiles";
import { type SavedFiles, UnsavedFiles } from "../storage/UnsavedFiles";

/** The Tags file, shared with the Tasks and Bookmarks. */
const TAGS = "Tags/tags.json";

/** What an Image's file name looks like: `<id>.<ext>`. */
const imageName = /^[a-z0-9]+\.(png|jpg|gif|webp)$/;

const decode = (bytes: Uint8Array) => new TextDecoder().decode(bytes);

/**
 * The Notes and the Attachments beside them, kept in the Origin Private File System. The core's store works on
 * files in memory; this opens it from `Notes/` and saves what it changed; a file the store removed is removed. Files in
 * subdirectories of `Notes/` are not read, and never touched. The Tags file is
 * shared, so the store is given the current one before it changes Tags (`refreshTags`).
 */
export class NoteFiles extends StoreFiles<NoteStore> {
  /** Called after the Tags file was written, for the Tasks to read it again. */
  onTagsSaved: () => void = () => {};

  static async open(storage: FileStorage): Promise<NoteFiles> {
    return new NoteFiles(await load(UnsavedFiles.of(storage)), storage, load);
  }

  /** Gives the store the Tags file as the Tasks left it, so that a new Tag doesn't undo theirs. */
  async refreshTags(): Promise<void> {
    await this.saving;
    const bytes = await this.files.read(TAGS);
    if (bytes) this.store.loadFile(TAGS, decode(bytes));
  }

  protected override saved(paths: string[]): void {
    if (paths.includes(TAGS)) this.onTagsSaved();
    super.saved(paths);
  }
}

/** A store of what the files in `Notes/` hold now. */
async function load(files: SavedFiles): Promise<NoteStore> {
  const root = NoteStore.folder();
  const paths: string[] = [];
  const texts: string[] = [];
  const attachments: { path: string; bytes: Uint8Array }[] = [];
  for (const name of await files.names(root)) {
    const path = `${root}/${name}`;
    const isImage = imageName.test(name);
    const bytes = isImage || name.endsWith(".md") ? await files.read(path) : undefined;
    if (!bytes) continue;
    // Attachments are held too, for the store to read them.
    if (isImage) attachments.push({ path, bytes });
    else {
      paths.push(path);
      texts.push(decode(bytes));
    }
  }
  const tags = await files.read(TAGS);
  if (tags) {
    paths.push(TAGS);
    texts.push(decode(tags));
  }
  const store = new NoteStore(paths, texts);
  for (const { path, bytes } of attachments) store.loadAttachment(path, bytes);
  return store;
}

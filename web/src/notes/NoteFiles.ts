import { NoteStore } from "../core/Core";
import type { FileStorage } from "../storage/FileStorage";
import { TAGS, TaggedFiles } from "../storage/TaggedFiles";
import { type SavedFiles, UnsavedFiles } from "../storage/UnsavedFiles";

/** What an Image's file name looks like: `<id>.<ext>`. */
const imageName = /^[a-z0-9]+\.(png|jpg|gif|webp)$/;

const decode = (bytes: Uint8Array) => new TextDecoder().decode(bytes);

/**
 * The Notes and the Attachments beside them, kept in the Origin Private File System. The core's store
 * works on files in memory; this opens it from `Notes/` and saves what it changed. Files in
 * subdirectories of `Notes/` are not read, and never touched.
 */
export class NoteFiles extends TaggedFiles<NoteStore> {
  static async open(storage: FileStorage): Promise<NoteFiles> {
    const files = UnsavedFiles.of(storage);
    return new NoteFiles(await load(files), files, load);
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

import { NoteStore } from "../core/Core";
import type { FileStorage } from "../storage/FileStorage";
import { TAGS, TaggedFiles } from "../storage/TaggedFiles";
import { type SavedFiles, UnsavedFiles } from "../storage/UnsavedFiles";

const decode = (bytes: Uint8Array) => new TextDecoder().decode(bytes);

/**
 * The Notes and the Attachments beside them, kept in the Origin Private File System. The core's store
 * works on files in memory; this opens it from `Notes/` and saves what it changed. Files in
 * subdirectories of `Notes/` are not read, and never touched.
 */
export class NoteFiles extends TaggedFiles<NoteStore> {
  static async open(storage: FileStorage): Promise<NoteFiles> {
    const files = UnsavedFiles.of(storage);
    return new NoteFiles(await load(files), files, load, NoteStore.folder());
  }
}

/** A store of what the files in `Notes/` hold now. */
async function load(files: SavedFiles): Promise<NoteStore> {
  const root = NoteStore.folder();
  const paths: string[] = [];
  const texts: string[] = [];
  for (const name of await files.names(root)) {
    const path = `${root}/${name}`;
    const bytes = name.endsWith(".md") ? await files.read(path) : undefined;
    if (!bytes) continue;
    paths.push(path);
    texts.push(decode(bytes));
  }
  const tags = await files.read(TAGS);
  if (tags) {
    paths.push(TAGS);
    texts.push(decode(tags));
  }
  return new NoteStore(paths, texts);
}

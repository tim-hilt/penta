import { BookmarkStore } from "../core/Core";
import type { FileStorage } from "../storage/FileStorage";
import { TaggedFiles } from "../storage/TaggedFiles";
import { type SavedFiles, UnsavedFiles } from "../storage/UnsavedFiles";

const decode = (bytes: Uint8Array) => new TextDecoder().decode(bytes);

/** The Highlight Colors, shared with Books (ADR-0034). */
const COLORS = "Colors/colors.json";

/**
 * The Bookmarks, kept in the Origin Private File System: `Bookmarks/<id>.md`, their state files
 * beside them, and the images. The core's store works on text files in memory; this opens it from
 * them and saves what it changed.
 */
export class BookmarkFiles extends TaggedFiles<BookmarkStore> {
  static async open(storage: FileStorage): Promise<BookmarkFiles> {
    const files = UnsavedFiles.of(storage);
    return new BookmarkFiles(await load(files), files, load, BookmarkStore.folder());
  }

  /** The Highlight Colors file as Sync or Books left it; `undefined` if there is none. */
  readColors(): Promise<Uint8Array | undefined> {
    return this.files.read(COLORS);
  }
}

/** A store of what `Bookmarks/` and the Tags file hold now. */
async function load(files: SavedFiles): Promise<BookmarkStore> {
  const folder = BookmarkStore.folder();
  const paths: string[] = [];
  const texts: string[] = [];
  const take = async (from: string, wanted: (name: string) => boolean) => {
    for (const name of await files.names(from)) {
      const bytes = wanted(name) ? await files.read(`${from}/${name}`) : undefined;
      if (!bytes) continue;
      paths.push(`${from}/${name}`);
      texts.push(decode(bytes));
    }
  };
  await take(folder, (name) => name.endsWith(".md"));
  await take(`${folder}/.state`, (name) => name.endsWith(".json"));
  await take("Tags", (name) => name === "tags.json");
  return new BookmarkStore(paths, texts);
}

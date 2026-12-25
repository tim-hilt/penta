import { BookmarkStore } from "../core/Core";
import type { FileStorage } from "../storage/FileStorage";
import { StoreFiles } from "../storage/StoreFiles";
import { type SavedFiles, UnsavedFiles } from "../storage/UnsavedFiles";

const decode = (bytes: Uint8Array) => new TextDecoder().decode(bytes);

/** What an image's file name looks like: `<id>.<ext>`, with no way out of the Bookmarks folder. */
const imageName = /^[a-z0-9]+\.(png|jpg|gif|webp)$/;

const TAGS = "Tags/tags.json";
/** The Highlight Colors, shared with Books (ADR-0034). */
const COLORS = "Colors/colors.json";

/**
 * The Bookmarks, kept in the Origin Private File System: `Bookmarks/<id>.md`, their state files
 * beside them, and the images. The core's store works on text files in memory; this opens it from
 * them and saves what it changed. Images are not held in memory: they are
 * read from storage when shown, and those the store wrote are let go once saved. The Tags file is shared with the Tasks, so the store is given
 * the current one before it changes Tags (`refreshTags`).
 */
export class BookmarkFiles extends StoreFiles<BookmarkStore> {
  /** Called after the Tags file was written, for the Tasks to read it again. */
  onTagsSaved: () => void = () => {};

  static async open(storage: FileStorage): Promise<BookmarkFiles> {
    return new BookmarkFiles(await load(UnsavedFiles.of(storage)), storage, load);
  }

  /** The bytes of the image `name` beside the Bookmarks; `undefined` if there is none. */
  async readImage(name: string): Promise<Uint8Array | undefined> {
    if (!imageName.test(name)) return undefined;
    const path = `${BookmarkStore.folder()}/${name}`;
    // Just made, perhaps not saved yet.
    return this.store.fileBytes(path) ?? this.files.read(path);
  }

  /** The Highlight Colors file as Sync or Books left it; `undefined` if there is none. */
  readColors(): Promise<Uint8Array | undefined> {
    return this.files.read(COLORS);
  }

  /** Gives the store the Tags file as the Tasks left it, so that a new Tag doesn't undo theirs. */
  async refreshTags(): Promise<void> {
    await this.saving;
    const bytes = await this.files.read(TAGS);
    if (bytes) this.store.loadFile(TAGS, decode(bytes));
  }

  protected override wrote(path: string, bytes: Uint8Array | undefined): void {
    if (bytes && isImage(path)) this.store.unloadFile(path);
  }

  protected override saved(paths: string[]): void {
    if (paths.includes(TAGS)) this.onTagsSaved();
    super.saved(paths);
  }
}

/** Whether `path` is an image beside the Bookmarks. */
const isImage = (path: string) =>
  path.startsWith(`${BookmarkStore.folder()}/`) && imageName.test(path.split("/")[1] ?? "");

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

import { BookmarkStore, bookmarksFolder, bookmarksTextFiles } from "../core/Core";
import type { FileStorage } from "../storage/FileStorage";
import type { StoreKind } from "../storage/StoreFiles";
import { TaggedFiles } from "../storage/TaggedFiles";

const BOOKMARKS: StoreKind<BookmarkStore> = {
  create: () => new BookmarkStore(),
  textFiles: bookmarksTextFiles,
  folder: bookmarksFolder,
};

/** The Highlight Colors, shared with Books (ADR-0034). */
const COLORS = "Colors/colors.json";

/** The Bookmarks, their state files and the images beside them, kept in the Origin Private File System. */
export class BookmarkFiles extends TaggedFiles<BookmarkStore> {
  static async open(storage: FileStorage): Promise<BookmarkFiles> {
    const files = new BookmarkFiles(BOOKMARKS, storage);
    await files.reload();
    return files;
  }

  /** The Highlight Colors file as Sync or Books left it; `undefined` if there is none. */
  readColors(): Promise<Uint8Array | undefined> {
    return this.files.read(COLORS);
  }
}

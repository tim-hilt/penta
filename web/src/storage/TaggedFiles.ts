import { type ChangingStore, StoreFiles } from "./StoreFiles";

/** The Tags file, shared by the Tasks, Notes and Bookmarks. */
export const TAGS = "Tags/tags.json";

/**
 * The files of a store that changes the Tags file beside the Tasks, whose file it is: the store is
 * given the current one before it changes Tags (`refreshTags`), and the Tasks are told after.
 */
export abstract class TaggedFiles<
  Store extends ChangingStore & { loadFile(path: string, text: string): void },
> extends StoreFiles<Store> {
  /** Called after the Tags file was written, for the Tasks to read it again. */
  onTagsSaved: () => void = () => {};

  /** Gives the store the Tags file as the Tasks left it, so that a new Tag doesn't undo theirs. */
  async refreshTags(): Promise<void> {
    await this.saving;
    const bytes = await this.files.read(TAGS);
    if (bytes) this.store.loadFile(TAGS, new TextDecoder().decode(bytes));
  }

  protected override saved(paths: string[]): void {
    if (paths.includes(TAGS)) this.onTagsSaved();
    super.saved(paths);
  }
}

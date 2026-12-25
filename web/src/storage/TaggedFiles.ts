import { type ChangingStore, StoreFiles } from "./StoreFiles";

/** The Tags file, shared by the Tasks, Notes and Bookmarks. */
export const TAGS = "Tags/tags.json";

/**
 * The files of a store that changes the Tags file beside the Tasks, whose file it is: the store is
 * given the current one before it changes Tags (`refreshTags`), and the Tasks are told after.
 */
export abstract class TaggedFiles<Store extends ChangingStore> extends StoreFiles<Store> {
  /** Called after the Tags file was written, for the Tasks to read it again. */
  onTagsSaved: () => void = () => {};

  /** Gives the store the Tags file as the Tasks left it, so that a new Tag doesn't undo theirs. */
  refreshTags(): Promise<void> {
    return this.refresh(async () => [TAGS]);
  }

  protected override saved(paths: string[]): void {
    if (paths.includes(TAGS)) this.onTagsSaved();
    super.saved(paths);
  }
}

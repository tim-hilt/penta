import type { StoredFile } from "./FileStorage";
import { FullStorage } from "./FullStorage";

/** A storage for tests that tells which files were read, not only looked at. */
export class ReadCountingStorage extends FullStorage {
  readPaths: string[] = [];
  /** Runs after a file was read, before the reader has its bytes. */
  onRead: (path: string) => void | Promise<void> = () => {};

  override async file(path: string): Promise<StoredFile | undefined> {
    const file = await super.file(path);
    if (!file) return undefined;
    const bytes = async () => {
      const read = await file.bytes();
      this.readPaths.push(path);
      await this.onRead(path);
      return read;
    };
    return { ...file, bytes };
  }
}

import { MemoryStorage } from "./MemoryStorage";

/** A `MemoryStorage` for tests whose writes fail while it is `full`; removing still works. */
export class FullStorage extends MemoryStorage {
  full = false;

  override async write(path: string, bytes: Uint8Array): Promise<void> {
    if (this.full) throw new DOMException("The storage is full.", "QuotaExceededError");
    await super.write(path, bytes);
  }
}

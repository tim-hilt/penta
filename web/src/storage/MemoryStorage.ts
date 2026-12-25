import type { FileInfo, FileStamp, FileStorage, StoredFile } from "./FileStorage";

/**
 * A `FileStorage` in memory: for tests. Modification times never repeat or go back, so that "newest first"
 * is decided even when writes come within a millisecond.
 */
export class MemoryStorage implements FileStorage {
  private readonly contents = new Map<string, { bytes: Uint8Array; modified: number }>();
  /** Folders made empty; the ones files are in need no entry. */
  private readonly made = new Set<string>();
  private last = 0;

  constructor(private readonly clock: () => number = Date.now) {}

  async files(folder: string): Promise<FileInfo[]> {
    const prefix = `${folder}/`;
    const found: FileInfo[] = [];
    for (const [path, { modified, bytes }] of this.contents) {
      const name = path.slice(prefix.length);
      if (path.startsWith(prefix) && !name.includes("/"))
        found.push({ name, modified, size: bytes.length });
    }
    return found;
  }

  async names(folder: string): Promise<string[]> {
    return (await this.files(folder)).map((file) => file.name);
  }

  async folders(folder: string): Promise<string[]> {
    const prefix = `${folder}/`;
    const found = new Set<string>();
    for (const path of [...this.contents.keys(), ...[...this.made].map((p) => `${p}/`)]) {
      const [first, ...rest] = path.slice(prefix.length).split("/");
      if (path.startsWith(prefix) && rest.length > 0) found.add(first);
    }
    return [...found];
  }

  async file(path: string): Promise<StoredFile | undefined> {
    const file = this.contents.get(path);
    if (!file) return undefined;
    const { modified, bytes } = file;
    return { modified, size: bytes.length, bytes: async () => bytes.slice() };
  }

  async read(path: string): Promise<Uint8Array | undefined> {
    return (await this.file(path))?.bytes();
  }

  async write(path: string, bytes: Uint8Array): Promise<FileStamp> {
    this.last = Math.max(this.clock(), this.last + 1);
    this.contents.set(path, { bytes: bytes.slice(), modified: this.last });
    return { modified: this.last, size: bytes.length };
  }

  async makeFolder(path: string): Promise<void> {
    this.made.add(path);
  }

  async remove(path: string): Promise<void> {
    this.contents.delete(path);
    this.made.delete(path);
    for (const other of [...this.contents.keys(), ...this.made]) {
      if (!other.startsWith(`${path}/`)) continue;
      this.contents.delete(other);
      this.made.delete(other);
    }
  }
}

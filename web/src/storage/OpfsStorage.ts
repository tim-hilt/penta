import type { FileInfo, FileStamp, FileStorage, StoredFile } from "./FileStorage";
import { inParallel } from "./inParallel";

/** How many files are looked at at once: the browser answers each from another process. */
const looksAtOnce = 16;

/**
 * A `FileStorage` on the Origin Private File System: the files are real files
 * of the site's private storage, written whole (a writable stream commits on
 * close, so a failed write leaves the old file).
 */
export class OpfsStorage implements FileStorage {
  constructor(private readonly root: Promise<FileSystemDirectoryHandle>) {}

  /** The root of this site's private file system. */
  static open(): OpfsStorage {
    return new OpfsStorage(navigator.storage.getDirectory());
  }

  async files(folder: string): Promise<FileInfo[]> {
    const found: FileInfo[] = [];
    await inParallel(await this.handles(folder), looksAtOnce, async (handle) => {
      const file = await unlessGone(handle.getFile());
      if (file) found.push({ name: handle.name, ...stampOfFile(file) });
    });
    return found;
  }

  async names(folder: string): Promise<string[]> {
    return (await this.handles(folder)).map((handle) => handle.name);
  }

  async folders(folder: string): Promise<string[]> {
    const directory = await this.directory(folder, false);
    const found: string[] = [];
    if (!directory) return found;
    for await (const handle of directory.values()) {
      if (handle.kind === "directory") found.push(handle.name);
    }
    return found;
  }

  /** The files directly in `folder`. */
  private async handles(folder: string): Promise<FileSystemFileHandle[]> {
    const directory = await this.directory(folder, false);
    const found: FileSystemFileHandle[] = [];
    if (!directory) return found;
    for await (const handle of directory.values()) {
      if (handle.kind === "file") found.push(handle as FileSystemFileHandle);
    }
    return found;
  }

  async file(path: string): Promise<StoredFile | undefined> {
    const handle = await this.handle(path, false);
    const file = handle && (await unlessGone(handle.getFile()));
    if (!file) return undefined;
    return { ...stampOfFile(file), bytes: async () => new Uint8Array(await file.arrayBuffer()) };
  }

  async read(path: string): Promise<Uint8Array | undefined> {
    return (await this.file(path))?.bytes();
  }

  async write(path: string, bytes: Uint8Array): Promise<FileStamp> {
    const handle = (await this.handle(path, true))!;
    const writable = await handle.createWritable();
    try {
      await writable.write(bytes as Uint8Array<ArrayBuffer>);
    } catch (error) {
      await writable.abort();
      throw error;
    }
    // Closing puts the bytes in place. No other write, of this tab or another, may do so before the
    // stamp is taken, which would then be the other's and hide it.
    return navigator.locks.request(`write ${path}`, async () => {
      await writable.close();
      const file = await unlessGone(handle.getFile());
      return file ? stampOfFile(file) : { modified: 0, size: bytes.length };
    });
  }

  async makeFolder(path: string): Promise<void> {
    await this.directory(path, true);
  }

  async remove(path: string): Promise<void> {
    const { parent, name } = split(path);
    const directory = await this.directory(parent, false);
    if (directory) await unlessGone(directory.removeEntry(name, { recursive: true }));
  }

  private async directory(
    path: string,
    create: boolean,
  ): Promise<FileSystemDirectoryHandle | undefined> {
    let directory: FileSystemDirectoryHandle | undefined = await this.root;
    for (const part of path.split("/").filter(Boolean)) {
      directory = await unlessGone(directory.getDirectoryHandle(part, { create }));
      if (!directory) return undefined;
    }
    return directory;
  }

  private async handle(path: string, create: boolean): Promise<FileSystemFileHandle | undefined> {
    const { parent, name } = split(path);
    const directory = await this.directory(parent, create);
    return directory && unlessGone(directory.getFileHandle(name, { create }));
  }
}

const stampOfFile = ({ lastModified, size }: File): FileStamp => ({ modified: lastModified, size });

/** What `found` gives, `undefined` if the file or folder isn't there. */
async function unlessGone<T>(found: Promise<T>): Promise<T | undefined> {
  try {
    return await found;
  } catch (error) {
    if (error instanceof DOMException && error.name === "NotFoundError") return undefined;
    throw error;
  }
}

function split(path: string): { parent: string; name: string } {
  const slash = path.lastIndexOf("/");
  return { parent: path.slice(0, Math.max(slash, 0)), name: path.slice(slash + 1) };
}

/** Tells whether a file was written since: when it was last written (milliseconds) and its size in bytes. */
export interface FileStamp {
  readonly modified: number;
  readonly size: number;
}

/** Whether both are of the same contents of a file, or both of none. */
export const sameStamp = (a: FileStamp | undefined, b: FileStamp | undefined) =>
  a?.modified === b?.modified && a?.size === b?.size;

/** Only the stamp of `file`, which may hold on to its bytes. */
export const stampOf = ({ modified, size }: FileStamp): FileStamp => ({ modified, size });

/** A file as listed. */
export interface FileInfo extends FileStamp {
  name: string;
}

/** A file as it was when it was asked for. */
export interface StoredFile extends FileStamp {
  /** Its bytes at that time; may reject if the file was written since. */
  bytes(): Promise<Uint8Array>;
}

/**
 * The little the Drawing store needs of a file system: folders of files, named
 * by `/`-separated paths. Implemented on the Origin Private File System
 * (`OpfsStorage`) and in memory (`MemoryStorage`, for tests). Paths are never empty and never leave the root.
 */
export interface FileStorage {
  /** The files directly in `folder`; none if there is no such folder. */
  files(folder: string): Promise<FileInfo[]>;
  /** Only the names of `files(folder)`: cheaper, as it looks at no file. */
  names(folder: string): Promise<string[]>;
  /** The folders directly in `folder`; none if there is no such folder. */
  folders(folder: string): Promise<string[]>;
  /** The file, not read yet, or `undefined` if there is no such file. */
  file(path: string): Promise<StoredFile | undefined>;
  /** The file's bytes, or `undefined` if there is no such file. */
  read(path: string): Promise<Uint8Array | undefined>;
  /**
   * Writes the file whole or not at all, making its folders. Sets its modification time to now.
   * Gives the stamp of what it wrote, never that of a write after it.
   */
  write(path: string, bytes: Uint8Array): Promise<FileStamp>;
  /** Makes the folder and the ones above it, empty; one there already is as wanted. */
  makeFolder(path: string): Promise<void>;
  /** Removes a file, or a folder with all it holds; nothing happens if it is not there. */
  remove(path: string): Promise<void>;
}

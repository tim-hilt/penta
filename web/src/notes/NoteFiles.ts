import { NoteStore, notesFolder, notesTextFiles } from "../core/Core";
import type { FileStorage } from "../storage/FileStorage";
import type { StoreKind } from "../storage/StoreFiles";
import { TaggedFiles } from "../storage/TaggedFiles";

const NOTES: StoreKind<NoteStore> = {
  create: () => new NoteStore(),
  textFiles: notesTextFiles,
  folder: notesFolder,
};

/**
 * The Notes and the Attachments beside them, kept in the Origin Private File System. Files in
 * subdirectories of `Notes/` are not read, and never touched.
 */
export class NoteFiles extends TaggedFiles<NoteStore> {
  static async open(storage: FileStorage): Promise<NoteFiles> {
    const files = new NoteFiles(NOTES, storage);
    await files.reload();
    return files;
  }
}

import { type Core, ExportScope, imageFileName } from "../../core/Core";
import { write } from "../gallery/DiskFiles";
import { browserFilePicking } from "../gallery/FilePicking";
import type { OpenDrawing } from "../gallery/OpenDrawing";
import { type Painter, makeImageFile, makeWholeImageFile } from "../imagefile/ImageFile";

/** A file for the user to keep. */
export interface DownloadedFile {
  name: string;
  bytes: Uint8Array;
  mimeType: string;
}

/** What `DrawingExport` needs from its surroundings: the browser's download and clipboard, and the picture of the Drawing. */
export interface DrawingExportPorts extends Painter {
  save(file: DownloadedFile): void;
  /** A one-off copy of the Drawing the user places; resolves when done or cancelled. */
  saveCopy(file: DownloadedFile): Promise<void>;
  /** Rejects if the browser refuses. */
  copy(imageFile: Uint8Array): Promise<void>;
}

/**
 * What the main menu does with the open Drawing: Save a Copy, an Image File of
 * the whole Drawing, and Export, an Image File of the Selection (or of the
 * Scene with nothing selected) to download or copy; files named after the Drawing.
 * A port of the Swift `DrawingFile`.
 */
export class DrawingExport {
  constructor(
    private readonly drawing: OpenDrawing,
    private readonly core: Core,
    private readonly ports: DrawingExportPorts,
  ) {}

  /** Copies the whole Drawing out as an Image File, Selection or not, with every change so far in it. */
  async saveCopy(): Promise<void> {
    await this.ports.saveCopy({
      name: imageFileName(this.drawing.name),
      bytes: await makeWholeImageFile(this.core, this.ports, await this.drawing.file()),
      mimeType: "image/png",
    });
  }

  /** The Image File Export makes, a PNG that holds its Drawing; `undefined` if there is nothing to export. */
  async image(): Promise<Uint8Array | undefined> {
    const { editor } = this.drawing;
    const scope = editor.selection().length > 0 ? ExportScope.Selection : ExportScope.Scene;
    const drawing = editor.drawingOf(scope);
    return drawing && makeImageFile(this.core, this.ports, drawing, scope);
  }

  download(imageFile: Uint8Array): void {
    this.ports.save({
      name: imageFileName(this.drawing.name),
      bytes: imageFile,
      mimeType: "image/png",
    });
  }

  /** Whether the browser took it. */
  async copyToClipboard(imageFile: Uint8Array): Promise<boolean> {
    try {
      await this.ports.copy(imageFile);
      return true;
    } catch {
      return false;
    }
  }
}

/** Hands `file` to the user through the browser's download. */
export function downloadInBrowser({ name, bytes, mimeType }: DownloadedFile): void {
  const url = URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type: mimeType }));
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  // The download has started by the time the task is over.
  setTimeout(() => URL.revokeObjectURL(url));
}

/** Puts the PNG `imageFile` on the clipboard through the Async Clipboard API. */
export function copyInBrowser(imageFile: Uint8Array): Promise<void> {
  const blob = new Blob([imageFile as Uint8Array<ArrayBuffer>], { type: "image/png" });
  return navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
}

/**
 * Lets the user choose where `file` goes (Chromium: a save picker in Downloads
 * with the name filled in), or downloads it under its name (Safari, Firefox).
 * Cancelling the picker does nothing. The file is written once and not kept.
 */
export async function saveCopyInBrowser(file: DownloadedFile): Promise<void> {
  if (!browserFilePicking.canSaveAs) return downloadInBrowser(file);
  const handle = await browserFilePicking.saveAs(file.name);
  if (handle) await write(handle, file.bytes);
}

import { browserImageCodec } from "../drawings/images/BrowserImageCodec";
import type { ImageCodec } from "../drawings/images/ImageImporter";

/** Where a Description's Attachments are kept (the Tasks store, ADR-0029). */
export interface AttachmentFiles {
  /** Keeps a PNG, JPEG, GIF, WebP, MP4 or MOV as it is; its reference. `undefined` for any other format. */
  addAttachment(bytes: Uint8Array): string | undefined;
  /** The bytes of the Attachment a reference names; `undefined` if there is none. */
  readAttachment(reference: string): Promise<Uint8Array | undefined>;
}

/**
 * The Attachments of a Description: adds pictures, converting what isn't a web
 * format to PNG through a canvas, and shows them as `<img>` from blob URLs,
 * made once per reference until `dispose`. It remembers what it added, for
 * the view around it to release (`takeAdded`).
 */
export class DescriptionAttachments {
  private readonly urls = new Map<string, Promise<string | undefined>>();
  /** The URLs already made, to show an Attachment on the draw that asks for it. */
  private readonly ready = new Map<string, string>();
  private added: string[] = [];
  /** Counts the disposals, so that a read still under way then makes no URL. */
  private disposals = 0;

  constructor(
    private readonly files: AttachmentFiles,
    private readonly codec: ImageCodec = browserImageCodec,
    /** The system clipboard unless handed in. */
    private readonly clipboard?: Pick<Clipboard, "write">,
  ) {}

  /** Stores a picture; its reference, or `undefined` if it is no picture the browser reads. */
  async add(bytes: Uint8Array): Promise<string | undefined> {
    let reference = this.files.addAttachment(bytes);
    if (reference === undefined) {
      // HEIC becomes a high-quality JPEG, any other picture a PNG; what the browser can't decode is refused.
      const heic = isHeic(bytes);
      const converted = await this.codec.encode(
        bytes,
        Infinity,
        heic ? "image/jpeg" : "image/png",
        heic ? 0.9 : 1,
      );
      reference = converted && this.files.addAttachment(converted.bytes);
    }
    if (reference !== undefined) this.added.push(reference);
    return reference;
  }

  /**
   * Puts the Attachment `reference` on the clipboard as PNG, the one picture type
   * every browser writes. Its bytes are handed over as a promise, so that
   * Safari still counts the write as part of the click that asked for it.
   */
  copy(reference: string): Promise<void> {
    const png = this.files.readAttachment(reference).then(async (bytes) => {
      const png =
        bytes &&
        (isPng(bytes) ? bytes : (await this.codec.encode(bytes, Infinity, "image/png", 1))?.bytes);
      if (!png) throw new Error(`Image ${reference} can't be read`);
      return new Blob([png as Uint8Array<ArrayBuffer>], { type: "image/png" });
    });
    return (this.clipboard ?? navigator.clipboard).write([new ClipboardItem({ "image/png": png })]);
  }

  /** The references `add` returned since the last call. */
  takeAdded(): string[] {
    const added = this.added;
    this.added = [];
    return added;
  }

  /** Makes `media` (an `img` or a `video`) show the Attachment `reference`, as soon as it is read; one that isn't there is marked `md-missing`. */
  show(media: HTMLImageElement | HTMLVideoElement, reference: string): void {
    const url = this.ready.get(reference);
    if (url !== undefined) {
      media.src = url;
      return;
    }
    let pending = this.urls.get(reference);
    if (!pending) {
      const disposals = this.disposals;
      pending = this.files.readAttachment(reference).then((bytes) => {
        if (!bytes || disposals !== this.disposals) return undefined;
        const url = URL.createObjectURL(
          new Blob([bytes as Uint8Array<ArrayBuffer>], { type: mimeType(reference) }),
        );
        this.ready.set(reference, url);
        return url;
      });
      this.urls.set(reference, pending);
    }
    void pending.then((url) => {
      if (url === undefined) media.classList.add("md-missing");
      else media.src = url;
    });
  }

  /** Lets the browser free the pictures, for when the Description goes away. */
  dispose(): void {
    this.disposals++;
    for (const url of this.ready.values()) URL.revokeObjectURL(url);
    this.ready.clear();
    this.urls.clear();
  }
}

/** The `ftyp` brands of a HEIC or HEIF picture. */
const HEIC_BRANDS = ["heic", "heix", "heim", "heis", "hevc", "hevx", "mif1", "msf1"];

const isHeic = (bytes: Uint8Array) =>
  new TextDecoder().decode(bytes.subarray(4, 8)) === "ftyp" &&
  HEIC_BRANDS.includes(new TextDecoder().decode(bytes.subarray(8, 12)));

/** The type of a Video by its reference's extension; none for pictures, which the browser tells by content. */
const mimeType = (reference: string) =>
  reference.endsWith(".mp4") ? "video/mp4" : reference.endsWith(".mov") ? "video/quicktime" : "";

const isPng = (bytes: Uint8Array) =>
  [0x89, 0x50, 0x4e, 0x47].every((byte, at) => bytes[at] === byte);

import { type ImageFile, importImage, pictureHeaderLength, pictureMimeType } from "../../core/Core";

/**
 * Prepares a pasted or dropped image for the core (ADR-0003). What it becomes,
 * and which sizes and qualities to try, the core decides (`importImage`); a codec
 * (the browser's, see `BrowserImageCodec`) does the pixel work. A port of the
 * Swift `ImageImporter`.
 */

/** The formats an image is converted to. */
export type OutputImageType = "image/png" | "image/jpeg";

/** The pixel work, by the browser in production. */
export interface ImageCodec {
  /** The size of the picture as it is shown (turned upright by its EXIF orientation); `undefined` if the bytes are no image the codec reads. */
  size(bytes: Uint8Array): Promise<{ width: number; height: number } | undefined>;
  /**
   * The picture at most `maxSide` px on its long side (never enlarged),
   * upright, encoded as `type` (`quality` 0...1 matters to JPEG only);
   * `undefined` if that fails.
   */
  encode(
    bytes: Uint8Array,
    maxSide: number,
    type: OutputImageType,
    quality: number,
  ): Promise<{ bytes: Uint8Array; width: number; height: number } | undefined>;
}

/**
 * What excalidraw.com calls the file: the SHA-1 of its bytes, as lower-case
 * hex. Taken of the original, before any downscaling, so that the same
 * picture is stored once however it was shrunk.
 */
export async function fileIdFor(bytes: Uint8Array): Promise<string> {
  const digest = await crypto.subtle.digest("SHA-1", bytes as Uint8Array<ArrayBuffer>);
  return Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, "0")).join("");
}

/** The first bytes of a picture, by which the core tells its format. */
export const pictureHeader = (bytes: Uint8Array) => bytes.subarray(0, pictureHeaderLength());

/** The picture `bytes` as PNG, the one type every browser puts on the clipboard; `undefined` if the codec can't read it. */
export async function asPng(bytes: Uint8Array, codec: ImageCodec): Promise<Uint8Array | undefined> {
  if (pictureMimeType(pictureHeader(bytes)) === "image/png") return bytes;
  return (await codec.encode(bytes, Infinity, "image/png", 1))?.bytes;
}

/**
 * The image in `data` ready to be inserted into a Drawing, or `undefined` if
 * the bytes are no image the codec understands, or none that can be made small enough.
 */
export async function prepareImage(
  data: Uint8Array,
  codec: ImageCodec,
): Promise<ImageFile | undefined> {
  const natural = await codec.size(data);
  if (!natural || !(natural.width > 0 && natural.height > 0)) return undefined;
  const { width, height } = natural;
  const fileId = await fileIdFor(data);
  const plan = importImage(pictureHeader(data), data.length, width, height);
  const { mimeType, longSides, qualities, maxSize } = plan;
  plan.free();
  if (longSides.length === 0) return { fileId, mimeType, bytes: data, width, height };

  for (const [at, side] of longSides.entries()) {
    const encoded = await codec.encode(data, side, mimeType as OutputImageType, qualities[at]);
    if (encoded && encoded.bytes.length <= maxSize) return { fileId, mimeType, ...encoded };
  }
  return undefined;
}

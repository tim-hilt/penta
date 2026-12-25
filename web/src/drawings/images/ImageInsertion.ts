import type { Editor } from "../../core/Core";
import { browserImageCodec } from "./BrowserImageCodec";
import { type ImageCodec, prepareImage } from "./ImageImporter";

/** What inserting images needs of the editor. */
export type ImageInsertionTarget = Pick<Editor, "insertImages" | "paste">;

/** What tells pictures from Image Files and prepares pictures. */
export interface ImageReaders {
  /** The Drawing (`.excalidraw` JSON) in a file, if it holds one (see `readDrawing`). */
  drawing(bytes: Uint8Array): Promise<Uint8Array | undefined>;
  codec?: ImageCodec;
  /** Whether the Canvas was left while the images were read, so that the editor is not to be touched any more. */
  gone?: () => boolean;
}

/**
 * Puts the images in `sources` (the bytes of image files, in any format the
 * browser reads) on the Canvas. A PNG that holds a Drawing (an Image File,
 * ADR-0041) adds its Elements, selected, as one undo step; every other image
 * is inserted as a picture. Both land around `at` (in the Canvas's coordinates)
 * where they were dropped, else in the middle of the view. What is neither
 * is skipped. Every route (file picker, drop, paste) ends here, as in
 * the Swift `CanvasImageInput`. Tells whether anything was inserted.
 */
export async function insertImages(
  editor: ImageInsertionTarget,
  sources: Uint8Array[],
  at: { x: number; y: number } | undefined,
  { drawing, codec = browserImageCodec, gone }: ImageReaders,
): Promise<boolean> {
  const found = await Promise.all(sources.map(drawing));
  const pictures = sources.filter((_, i) => found[i] === undefined);
  const prepared = await Promise.all(pictures.map((source) => prepareImage(source, codec)));
  if (gone?.()) return false;
  const files = prepared.filter((file) => file !== undefined);
  if (files.length > 0) editor.insertImages(files, at);
  let inserted = files.length > 0;
  for (const json of found) {
    if (json && editor.paste(new TextDecoder().decode(json), at)) inserted = true;
  }
  return inserted;
}

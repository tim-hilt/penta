import type { Core, ExportScope } from "../../core/Core";

/** Draws the picture of a scope as PNG; `undefined` if there is nothing to draw. A port, so that tests need no GPU. */
export interface Painter {
  paint(scope: ExportScope): Promise<Uint8Array | undefined>;
}

/** What the Image File module needs of the core. */
export type ImageFileCore = Pick<Core, "embedDrawing" | "extractDrawing" | "isDrawing">;

const pipe = async (bytes: Uint8Array, stream: CompressionStream | DecompressionStream) =>
  new Uint8Array(
    await new Response(
      new Blob([bytes as Uint8Array<ArrayBuffer>]).stream().pipeThrough(stream),
    ).arrayBuffer(),
  );

/**
 * The Image File (ADR-0041) of `drawing`: the picture of `scope` with the
 * Drawing embedded. `undefined` if there is nothing to draw.
 */
export async function makeImageFile(
  core: ImageFileCore,
  painter: Painter,
  drawing: Uint8Array,
  scope: ExportScope,
): Promise<Uint8Array | undefined> {
  const png = await painter.paint(scope);
  if (!png) return undefined;
  return core.embedDrawing(png, await pipe(drawing, new CompressionStream("deflate")));
}

/**
 * The Drawing in a file: `.excalidraw` JSON, an Image File, or any PNG with a
 * Drawing embedded. `undefined` for other bytes: not a Drawing.
 */
export async function readDrawing(
  core: ImageFileCore,
  bytes: Uint8Array,
): Promise<Uint8Array | undefined> {
  const found = core.extractDrawing(bytes);
  if (!found) return core.isDrawing(bytes) ? bytes : undefined;
  if (!found.compressed) return found.bytes;
  try {
    return await pipe(found.bytes, new DecompressionStream("deflate"));
  } catch {
    return undefined; // a broken chunk
  }
}

import { type Core, ExportScope } from "../../core/Core";
import { encodePng } from "../gallery/PngEncoder";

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
  return png && embed(core, png, drawing);
}

const blankSide = 32;

/**
 * The Image File of the whole `drawing`; an empty Drawing gets a small blank
 * white picture, so that the file stays a valid PNG.
 */
export async function makeWholeImageFile(
  core: ImageFileCore,
  painter: Painter,
  drawing: Uint8Array,
): Promise<Uint8Array> {
  const png =
    (await painter.paint(ExportScope.Scene)) ??
    (await encodePng({
      width: blankSide,
      height: blankSide,
      rgba: new Uint8Array(blankSide * blankSide * 4).fill(255),
    }));
  return (await embed(core, png, drawing))!;
}

/** `png` with `drawing` deflated and embedded; `undefined` if `png` is no PNG. */
async function embed(core: ImageFileCore, png: Uint8Array, drawing: Uint8Array) {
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
  let drawing = bytes;
  if (found?.tag === "Compressed") {
    try {
      drawing = await pipe(found.field0, new DecompressionStream("deflate"));
    } catch {
      return undefined; // a broken chunk
    }
  } else if (found) drawing = found.field0;
  return core.isDrawing(drawing) ? drawing : undefined;
}

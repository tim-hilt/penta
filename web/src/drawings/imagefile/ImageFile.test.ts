import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { type Core, ExportScope, loadCore } from "../../core/Core";
import { encodePng } from "../gallery/PngEncoder";
import { type Painter, makeImageFile, readDrawing } from "./ImageFile";

const generated = new URL("../../../generated/", import.meta.url);
let core: Core;
beforeAll(async () => {
  core = await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)));
});

const text = new TextEncoder();
const document = text.encode('{"type":"excalidraw","version":2,"elements":[]}');
const pixel = () => encodePng({ width: 1, height: 1, rgba: new Uint8Array(4).fill(255) });
const painter = (png?: Uint8Array): Painter => ({ paint: async () => png });

describe("Image File", () => {
  it("holds the Drawing it was made from, and still is the picture", async () => {
    const picture = await pixel();
    const file = (await makeImageFile(core, painter(picture), document, ExportScope.Scene))!;
    expect(file.length).toBeGreaterThan(picture.length);
    expect(await readDrawing(core, file)).toEqual(document);
    // The picture's chunks are unchanged: embedding twice leaves one Drawing.
    const again = (await makeImageFile(core, painter(file), document, ExportScope.Scene))!;
    expect(again).toEqual(file);
  });

  it("is nothing when there is no picture", async () => {
    expect(await makeImageFile(core, painter(), document, ExportScope.Scene)).toBeUndefined();
  });

  it("asks the painter for the scope", async () => {
    const scopes: ExportScope[] = [];
    const spy: Painter = { paint: async (scope) => (scopes.push(scope), pixel()) };
    await makeImageFile(core, spy, document, ExportScope.Selection);
    expect(scopes).toEqual([ExportScope.Selection]);
  });
});

describe("reading a Drawing", () => {
  it("takes .excalidraw JSON as it is", async () => {
    expect(await readDrawing(core, document)).toEqual(document);
  });

  it("reads a PNG that excalidraw.com exported with Embed scene", async () => {
    const fixture = readFileSync(
      new URL("../../../../crates/drawing/tests/fixtures/excalidraw-embedded.png", import.meta.url),
    );
    const drawing = (await readDrawing(core, new Uint8Array(fixture)))!;
    expect(core.isDrawing(drawing)).toBe(true);
  });

  it("reports a PNG without a Drawing, and other bytes, as not a Drawing", async () => {
    expect(await readDrawing(core, await pixel())).toBeUndefined();
    expect(await readDrawing(core, text.encode("hello"))).toBeUndefined();
  });

  it("reports a PNG that embeds other JSON as not a Drawing", async () => {
    const other = (await makeImageFile(
      core,
      painter(await pixel()),
      text.encode('{"a":1}'),
      ExportScope.Scene,
    ))!;
    expect(core.extractDrawing(other)).toBeDefined();
    expect(await readDrawing(core, other)).toBeUndefined();
  });
});

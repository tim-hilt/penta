import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { type Core, type Editor, loadCore } from "../../core/Core";
import { Excalifont } from "../text/Excalifont";
import { Tool } from "../../core/Core";
import { insertImages, type ImageReaders } from "./ImageInsertion";
import type { ImageCodec } from "./ImageImporter";

/**
 * Pasting and dropping images through the Canvas: the pictures are prepared
 * for the core, inserted as Elements and kept in the Drawing. A port of the
 * Swift `InsertImagesTests`; the platform's drag and paste events only deliver
 * bytes to `insertImages`, which is where these tests start.
 */

const generated = new URL("../../../generated/", import.meta.url);
const font = new Excalifont(
  new Uint8Array(readFileSync(new URL("Excalifont-Regular.ttf", generated))),
);
let core: Core;
beforeAll(async () => {
  core = await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)), font);
});

const png = Uint8Array.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 7]);
const text = new TextEncoder().encode("hello");

/** Every file starting like a PNG is a 40 x 40 picture; other bytes are no image. */
const codec: ImageCodec = {
  async size(bytes) {
    return bytes[0] === 0x89 ? { width: 40, height: 40 } : undefined;
  },
  async encode() {
    throw new Error("small pictures are kept as they are");
  },
};

/** No file holds a Drawing unless a test says so. */
const readers: ImageReaders = { drawing: async () => undefined, codec };

function makeEditor(): Editor {
  const editor = core.makeEditor();
  editor.setViewSize(800, 600);
  return editor;
}

describe("insertImages", () => {
  it("makes a pasted image the selected image Element", async () => {
    const editor = makeEditor();

    const inserted = await insertImages(editor, [png], undefined, readers);

    expect(inserted).toBe(true);
    expect(editor.elementCount()).toBe(1);
    expect(editor.selection()).toHaveLength(1);
    expect(editor.canUndo()).toBe(true);
    editor.free();
  });

  it("centres a dropped image on the drop point", async () => {
    const editor = makeEditor();

    await insertImages(editor, [png], { x: 100, y: 80 }, readers);

    const saved = new TextDecoder().decode(editor.save());
    expect(saved).toMatch(/"x": 80\b/);
    expect(saved).toMatch(/"y": 60\b/);
    editor.free();
  });

  it("stores the file's bytes in the Drawing under its id", async () => {
    const editor = makeEditor();

    await insertImages(editor, [png], undefined, readers);

    const id = /"fileId": "([^"]+)"/.exec(new TextDecoder().decode(editor.save()))![1];
    expect(editor.fileBytes(id)).toEqual(png);
    editor.free();
  });

  it("is undoable", async () => {
    const editor = makeEditor();
    await insertImages(editor, [png], undefined, readers);

    editor.undo();

    expect(editor.elementCount()).toBe(0);
    editor.free();
  });

  it("skips what is no image and does nothing if nothing is", async () => {
    const editor = makeEditor();

    expect(await insertImages(editor, [text], undefined, readers)).toBe(false);

    expect(editor.elementCount()).toBe(0);
    expect(editor.canUndo()).toBe(false);
    editor.free();
  });

  it("inserts the images among the sources and skips the others", async () => {
    const editor = makeEditor();
    const other = Uint8Array.from([...png, 8]);

    await insertImages(editor, [png, text, other], undefined, readers);

    expect(editor.elementCount()).toBe(2);
    expect(editor.selection()).toHaveLength(2);
    editor.free();
  });

  it("returns the Tool to the Selection", async () => {
    const editor = makeEditor();
    editor.setTool(Tool.Rectangle);

    await insertImages(editor, [png], undefined, readers);

    expect(editor.tool()).toBe(Tool.Selection);
    editor.free();
  });
});

describe("insertImages of an Image File", () => {
  const board = new TextEncoder().encode(
    JSON.stringify({
      type: "excalidraw",
      version: 2,
      elements: [
        { id: "a", type: "rectangle", x: 0, y: 0, width: 50, height: 30 },
        { id: "b", type: "ellipse", x: 100, y: 0, width: 50, height: 30 },
      ],
      appState: {},
      files: {},
    }),
  );
  /** `png` holds the Drawing `board`; the other bytes hold none. */
  const withBoard: ImageReaders = {
    drawing: async (bytes) => (bytes === png ? board : undefined),
    codec,
  };

  it("adds its Elements, selected, as one undo step", async () => {
    const editor = makeEditor();

    expect(await insertImages(editor, [png], { x: 400, y: 300 }, withBoard)).toBe(true);

    expect(editor.elementCount()).toBe(2);
    expect(editor.selection()).toHaveLength(2);
    // The Elements' middle (75, 15) lands on the point.
    const saved = new TextDecoder().decode(editor.save());
    expect(saved).toMatch(/"x": 325\b/);
    expect(saved).toMatch(/"x": 425\b/);
    expect(saved).toMatch(/"y": 285\b/);
    editor.undo();
    expect(editor.elementCount()).toBe(0);
    editor.free();
  });

  it("does not insert the picture as well", async () => {
    const editor = makeEditor();

    await insertImages(editor, [png], undefined, withBoard);

    expect(new TextDecoder().decode(editor.save())).not.toContain('"type": "image"');
    editor.free();
  });

  it("goes beside a plain picture, which is inserted as before", async () => {
    const editor = makeEditor();
    const photo = Uint8Array.from([...png, 9]);

    await insertImages(editor, [photo, png], undefined, withBoard);

    expect(editor.elementCount()).toBe(3);
    editor.free();
  });
});

describe("images in the core's geometry", () => {
  it("are read in place with their file's id", async () => {
    const editor = makeEditor();
    await insertImages(editor, [png], undefined, readers);

    const geometry = editor.geometry();
    const seen = geometry.withBuffers((buffers) => ({
      count: buffers.images.length,
      width: buffers.images.at(0).width,
      id: new TextDecoder().decode(buffers.fileIds),
    }));
    geometry.free();

    expect(seen.count).toBe(1);
    expect(seen.width).toBeGreaterThan(0);
    expect(seen.id).toMatch(/^[0-9a-f]{40}$/);
    editor.free();
  });
});

describe("insertImages into a Canvas that is left meanwhile", () => {
  it("inserts nothing, as the editor is gone", async () => {
    const editor = makeEditor();
    const inserted = await insertImages(editor, [png], undefined, {
      ...readers,
      gone: () => true,
    });
    expect(inserted).toBe(false);
    expect(editor.elementCount()).toBe(0);
    editor.free();
  });
});

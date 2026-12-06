import { readFileSync } from "node:fs";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { type Core, ExportScope, Tool, loadCore } from "../../core/Core";
import { DrawingStore } from "../gallery/DrawingStore";
import { OpenDrawing } from "../gallery/OpenDrawing";
import { MemoryStorage } from "../../storage/MemoryStorage";
import { encodePng } from "../gallery/PngEncoder";
import { type Painter, readDrawing } from "../imagefile/ImageFile";
import { drag } from "../testing/Gestures";
import { type DownloadedFile, DrawingExport, saveCopyInBrowser } from "./DrawingExport";

const generated = new URL("../../../generated/", import.meta.url);
const sample = new Uint8Array(readFileSync(new URL("sample.excalidraw", generated)));
let core: Core;
beforeAll(async () => {
  core = await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)));
});

async function open({ empty = false } = {}) {
  const store = new DrawingStore(new MemoryStorage(), core);
  const start = empty ? core.makeEditor().save() : sample;
  const drawing = await OpenDrawing.open(await store.add(start, "Sample plan"), store, core);
  const saved: DownloadedFile[] = [];
  const copied: Uint8Array[] = [];
  // The fake painter draws a white pixel.
  const picture = await encodePng({ width: 1, height: 1, rgba: new Uint8Array(4).fill(255) });
  const paint = vi.fn<Painter["paint"]>(async () => picture);
  const copy = vi.fn(async (bytes: Uint8Array) => void copied.push(bytes));
  const exporter = new DrawingExport(drawing, core, {
    save: (file) => void saved.push(file),
    saveCopy: async (file) => void saved.push(file),
    paint,
    copy,
  });
  return { drawing, store, saved, copied, paint, copy, exporter };
}

describe("Save a Copy", () => {
  it("is an Image File of the whole Drawing, named after it", async () => {
    const { exporter, saved, drawing } = await open();
    await exporter.saveCopy();
    expect(saved).toHaveLength(1);
    expect(saved[0].name).toBe("Sample plan.excalidraw.png");
    expect(saved[0].mimeType).toBe("image/png");
    const embedded = (await readDrawing(core, saved[0].bytes))!;
    expect(elementCount(embedded)).toBe(drawing.editor.elementCount());
  });

  it("holds the whole Drawing with a Selection, and changes not yet autosaved", async () => {
    const { exporter, saved, drawing, paint } = await open();
    const before = drawing.editor.elementCount();
    drawing.editor.setTool(Tool.Rectangle);
    drag(drawing.editor, [
      [10, 10],
      [90, 60],
    ]);
    drawing.editorDidChange();
    expect(drawing.editor.selection().length).toBeGreaterThan(0);

    await exporter.saveCopy();

    expect(paint).toHaveBeenCalledWith(ExportScope.Scene);
    expect(elementCount((await readDrawing(core, saved[0].bytes))!)).toBeGreaterThan(before);
    expect(elementCount((await readDrawing(core, saved[0].bytes))!)).toBe(
      drawing.editor.elementCount(),
    );
  });

  it("writes a blank picture for an empty Drawing", async () => {
    const { exporter, saved, paint } = await open({ empty: true });
    paint.mockResolvedValue(undefined);
    await exporter.saveCopy();
    expect(elementCount((await readDrawing(core, saved[0].bytes))!)).toBe(0);
  });
});

const elementCount = (bytes: Uint8Array) => {
  const editor = core.makeEditor();
  editor.load(bytes);
  const count = editor.elementCount();
  editor.free();
  return count;
};

describe("Export", () => {
  it("is an Image File of the Scene with nothing selected, which holds the whole Drawing", async () => {
    const { exporter, drawing, paint } = await open();
    expect(drawing.editor.selection()).toEqual([]);
    const image = (await exporter.image())!;
    expect(paint).toHaveBeenCalledWith(ExportScope.Scene);
    const embedded = (await readDrawing(core, image))!;
    expect(elementCount(embedded)).toBe(drawing.editor.elementCount());
  });

  it("is an Image File of the Selection, which holds the Selection's Elements", async () => {
    const { exporter, drawing, paint } = await open();
    drawing.editor.selectAll();
    const selected = elementCount(drawing.editor.drawingOf(ExportScope.Selection)!);
    expect(selected).toBeGreaterThan(0);
    const image = (await exporter.image())!;
    expect(paint).toHaveBeenCalledWith(ExportScope.Selection);
    expect(elementCount((await readDrawing(core, image))!)).toBe(selected);
  });

  it("is nothing when there is nothing to paint", async () => {
    const { exporter, paint } = await open();
    paint.mockResolvedValue(undefined);
    expect(await exporter.image()).toBeUndefined();
  });

  it("downloads the Image File as <Drawing>.excalidraw.png", async () => {
    const { exporter, saved } = await open();
    exporter.download(new Uint8Array([1, 2, 3]));
    expect(saved).toEqual([
      {
        name: "Sample plan.excalidraw.png",
        bytes: new Uint8Array([1, 2, 3]),
        mimeType: "image/png",
      },
    ]);
  });

  it("copies the Image File to the clipboard, and says whether it could", async () => {
    const { exporter, copied, copy } = await open();
    expect(await exporter.copyToClipboard(new Uint8Array([1]))).toBe(true);
    expect(copied).toEqual([new Uint8Array([1])]);
    copy.mockRejectedValue(new DOMException("denied", "NotAllowedError"));
    expect(await exporter.copyToClipboard(new Uint8Array([2]))).toBe(false);
  });
});

describe("Save a Copy in the browser", () => {
  const file = {
    name: "arch.excalidraw.png",
    bytes: new Uint8Array([1, 2]),
    mimeType: "application/json",
  };
  afterEach(() => vi.unstubAllGlobals());

  it("with a save picker (Chromium) starts in Downloads under the Drawing's name and writes the bytes", async () => {
    const written: Blob[] = [];
    const close = vi.fn(async () => {});
    const picker = vi.fn(async () => ({
      createWritable: async () => ({ write: async (b: Blob) => void written.push(b), close }),
    }));
    vi.stubGlobal("showSaveFilePicker", picker);
    await saveCopyInBrowser(file);
    expect(picker).toHaveBeenCalledWith(
      expect.objectContaining({ suggestedName: "arch.excalidraw.png", startIn: "downloads" }),
    );
    expect(new Uint8Array(await written[0].arrayBuffer())).toEqual(file.bytes);
    expect(close).toHaveBeenCalled();
  });

  it("does nothing when the picker is cancelled", async () => {
    vi.stubGlobal("showSaveFilePicker", async () => {
      throw new DOMException("cancelled", "AbortError");
    });
    await expect(saveCopyInBrowser(file)).resolves.toBeUndefined();
  });

  it("without a picker (Safari, Firefox) downloads under the Drawing's name", async () => {
    const link = { href: "", download: "", click: vi.fn() };
    vi.stubGlobal("document", { createElement: () => link });
    vi.stubGlobal("URL", { createObjectURL: () => "blob:x", revokeObjectURL() {} });
    await saveCopyInBrowser(file);
    expect(link.download).toBe("arch.excalidraw.png");
    expect(link.click).toHaveBeenCalled();
  });
});

import { readFileSync } from "node:fs";
import { beforeAll, beforeEach, describe, expect, it } from "vitest";
import { type Core, type Editor, Tool, loadCore } from "../../core/Core";
import { MemoryStorage } from "../../storage/MemoryStorage";
import { Excalifont } from "../text/Excalifont";
import { drag } from "../testing/Gestures";
import { DiskFiles, type FileHandle, type HandleKeeper, NotADrawing } from "./DiskFiles";
import { DrawingStore } from "./DrawingStore";
import { Gallery } from "./Gallery";
import { Thumbnails } from "./Thumbnails";

const generated = new URL("../../../generated/", import.meta.url);
const font = new Excalifont(
  new Uint8Array(readFileSync(new URL("Excalifont-Regular.ttf", generated))),
);

let core: Core;
beforeAll(async () => {
  core = await loadCore(readFileSync(new URL("pkm_web_bg.wasm", generated)), font);
});

/** A file outside the app: what a picker hands over, with the permission the browser holds. */
class FakeFile implements FileHandle {
  bytes: Uint8Array | undefined;
  permission = "granted";
  writes = 0;
  constructor(
    readonly name: string,
    bytes?: Uint8Array,
  ) {
    this.bytes = bytes;
  }
  async getFile() {
    if (!this.bytes) throw new DOMException("gone", "NotFoundError");
    const bytes = this.bytes;
    return { arrayBuffer: async () => bytes.slice().buffer };
  }
  async createWritable() {
    return {
      write: async (blob: Blob) => {
        this.bytes = new Uint8Array(await blob.arrayBuffer());
      },
      close: async () => void this.writes++,
    };
  }
  async queryPermission() {
    return this.permission;
  }
  async isSameEntry(other: FileHandle): Promise<boolean> {
    return other === this;
  }
}

class MemoryHandles implements HandleKeeper {
  readonly kept = new Map<string, FileHandle>();
  async get(itemId: string) {
    return this.kept.get(itemId);
  }
  async put(itemId: string, handle: FileHandle) {
    this.kept.set(itemId, handle);
  }
  async delete(itemId: string) {
    this.kept.delete(itemId);
  }
}

/** A Drawing of rectangles, one per `to`, as bytes. */
function drawing(...to: number[]): Uint8Array {
  const editor = core.makeEditor();
  draw(editor, ...to);
  const bytes = editor.save();
  editor.free();
  return bytes;
}

function draw(editor: Editor, ...to: number[]) {
  for (const x of to) {
    editor.setTool(Tool.Rectangle);
    drag(editor, [
      [10, 10],
      [x, 60],
    ]);
  }
}

const text = (bytes: Uint8Array | undefined) => new TextDecoder().decode(bytes);
const elementCount = (bytes: Uint8Array) => {
  const editor = core.makeEditor();
  editor.load(bytes);
  const count = editor.elementCount();
  editor.free();
  return count;
};

let storage: MemoryStorage;
let store: DrawingStore;
let handles: MemoryHandles;
let gallery: Gallery;
beforeEach(async () => {
  storage = new MemoryStorage();
  store = new DrawingStore(storage, core);
  handles = new MemoryHandles();
  const diskFiles = new DiskFiles(store, core, storage, handles);
  gallery = await Gallery.start(
    store,
    core,
    new Thumbnails(store, { render: async () => undefined }),
    { autosaveDelay: 50, diskFiles },
  );
});

const names = async () => (await store.list()).map((entry) => entry.name);

describe("Open", () => {
  it("makes a Drawing of the file, named after it, and keeps the file's handle", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50, 80));
    await gallery.openFile(file);
    expect(gallery.failure).toBeUndefined();
    expect(await names()).toEqual(["arch"]);
    expect(gallery.open!.editor.elementCount()).toBe(2);
    expect([...handles.kept.values()]).toEqual([file]);
  });

  it("takes the next free name if the Gallery has that one", async () => {
    await store.add(drawing(30), "arch");
    await gallery.openFile(new FakeFile("arch.excalidraw", drawing(50)));
    expect((await names()).sort()).toEqual(["arch", "arch 2"]);
  });

  it("opens the Drawing the file already is the Disk File of", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    await gallery.close();
    await gallery.openFile(file);
    expect(await names()).toEqual(["arch"]);
    expect(gallery.open).toBeDefined();
  });

  it("gives the Drawing a fresh Item ID if an untied Drawing has the file's", async () => {
    const bytes = drawing(50);
    await store.add(bytes, "copy");
    await gallery.openFile(new FakeFile("arch.excalidraw", bytes));
    await gallery.close();
    expect((await names()).sort()).toEqual(["arch", "copy"]);
    const [first, second] = gallery.drawings;
    expect(first.itemId).not.toBe(second.itemId);
    expect([...handles.kept.keys()]).toEqual([gallery.drawings.find((e) => e.name === "arch")!.id]);
  });

  it("fails for a file that is no Drawing", async () => {
    await gallery.openFile(new FakeFile("notes.excalidraw", new TextEncoder().encode("hello")));
    expect(gallery.failure).toBeDefined();
    expect(await names()).toEqual([]);
    expect(handles.kept.size).toBe(0);
  });

  it("is refused by the DiskFiles for a file that is no Drawing", async () => {
    const diskFiles = new DiskFiles(store, core, storage, handles);
    await expect(diskFiles.open(new FakeFile("x", new Uint8Array([1])))).rejects.toThrow(
      NotADrawing,
    );
  });

  it("viewing without changing never writes the Disk File", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    const before = file.writes;
    await gallery.open!.saveNow();
    await gallery.close();
    expect(file.writes).toBe(before);
  });
});

describe("Import", () => {
  it("makes an untied Drawing of a copy, named after the file", async () => {
    await gallery.importFile({ name: "arch.excalidraw", bytes: drawing(50) });
    expect(await names()).toEqual(["arch"]);
    expect(handles.kept.size).toBe(0);
  });

  it("gives the copy a fresh Item ID if the Gallery has the file's", async () => {
    const bytes = drawing(50);
    await gallery.importFile({ name: "a.excalidraw", bytes });
    await gallery.close();
    await gallery.importFile({ name: "b.excalidraw", bytes });
    await gallery.close();
    const [first, second] = gallery.drawings;
    expect(first.itemId).toBeDefined();
    expect(first.itemId).not.toBe(second.itemId);
  });
});

describe("a tied Drawing", () => {
  it("writes the Disk File with every autosave, in the Drawing's file format", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    const drawn = gallery.open!;
    draw(drawn.editor, 80);
    drawn.editorDidChange();
    await drawn.saveNow();
    expect(elementCount(file.bytes!)).toBe(2);
    expect(file.bytes).toEqual(await store.open("arch"));
  });

  it("takes in edits made to the Disk File outside the app when it is opened", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    await gallery.close();
    file.bytes = await withExtraRectangle(file.bytes!);
    await gallery.openDrawing(gallery.drawings[0].id);
    expect(gallery.open!.editor.elementCount()).toBe(2);
    expect(elementCount(await store.open("arch"))).toBe(2);
  });

  it("takes in outside edits into the open Drawing when the page comes back to the front", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    const drawn = gallery.open!;
    let merged = 0;
    drawn.onMerged = () => merged++;
    file.bytes = await withExtraRectangle(file.bytes!);
    await drawn.cameToFront();
    expect(drawn.editor.elementCount()).toBe(2);
    expect(merged).toBe(1);
  });

  it("merges outside edits with unsaved ones per Element", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    const drawn = gallery.open!;
    draw(drawn.editor, 90);
    file.bytes = await withExtraRectangle(file.bytes!);
    await drawn.cameToFront();
    await drawn.saveNow();
    expect(drawn.editor.elementCount()).toBe(3);
    expect(elementCount(file.bytes!)).toBe(3);
  });

  it("leaves the Disk File alone without permission, and catches up once it is given", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    const drawn = gallery.open!;
    file.permission = "prompt";
    draw(drawn.editor, 80);
    drawn.editorDidChange();
    await drawn.saveNow();
    expect(elementCount(file.bytes!)).toBe(1);
    expect(elementCount(await store.open("arch"))).toBe(2);
    file.permission = "granted";
    await drawn.cameToFront();
    expect(elementCount(file.bytes!)).toBe(2);
  });

  it("keeps the last-exchanged bytes on the Device, outside the Drawings folder", async () => {
    await gallery.openFile(new FakeFile("arch.excalidraw", drawing(50)));
    await gallery.close();
    const [{ id }] = gallery.drawings;
    expect(await storage.read(`DiskFiles/${id}`)).toBeDefined();
    expect((await storage.files("Drawings")).map((f) => f.name)).toEqual(["arch.excalidraw"]);
  });

  it("is untouched by a Disk File that is no Drawing any more", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    file.bytes = new TextEncoder().encode("oops");
    const drawn = gallery.open!;
    draw(drawn.editor, 80);
    drawn.editorDidChange();
    await drawn.saveNow();
    expect(text(file.bytes)).toBe("oops");
  });
});

describe("Save As", () => {
  it("writes the Drawing to the file, names it after the file and keeps the file in step", async () => {
    await gallery.createDrawing("sketch");
    const drawn = gallery.open!;
    draw(drawn.editor, 50);
    const file = new FakeFile("arch.excalidraw");
    await gallery.saveOpenAs(file);
    expect(gallery.failure).toBeUndefined();
    expect(drawn.name).toBe("arch");
    expect(await names()).toEqual(["arch"]);
    expect(elementCount(file.bytes!)).toBe(1);
    draw(drawn.editor, 80);
    drawn.editorDidChange();
    await drawn.saveNow();
    expect(elementCount(file.bytes!)).toBe(2);
    expect(file.bytes).toEqual(await store.open("arch"));
  });

  it("takes the next free name if the Gallery has that one", async () => {
    await store.add(drawing(30), "arch");
    await gallery.createDrawing("sketch");
    await gallery.saveOpenAs(new FakeFile("arch.excalidraw"));
    expect(gallery.open!.name).toBe("arch 2");
    expect((await names()).sort()).toEqual(["arch", "arch 2"]);
  });

  it("moves the tie of a Drawing that has a Disk File, leaving the old file as it is", async () => {
    const old = new FakeFile("old.excalidraw", drawing(50));
    await gallery.openFile(old);
    const before = old.bytes;
    const next = new FakeFile("new.excalidraw");
    await gallery.saveOpenAs(next);
    const drawn = gallery.open!;
    draw(drawn.editor, 80);
    drawn.editorDidChange();
    await drawn.saveNow();
    expect(old.bytes).toEqual(before);
    expect(elementCount(next.bytes!)).toBe(2);
    expect([...handles.kept.values()]).toEqual([next]);
  });

  it("makes opening the file open the Drawing", async () => {
    await gallery.createDrawing("sketch");
    const file = new FakeFile("arch.excalidraw");
    await gallery.saveOpenAs(file);
    await gallery.close();
    await gallery.openFile(file);
    expect(await names()).toEqual(["arch"]);
    expect(gallery.open!.name).toBe("arch");
  });

  it("onto another Drawing's Disk File replaces the file and ends the other's tie", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    await gallery.close();
    await gallery.createDrawing("sketch");
    const drawn = gallery.open!;
    draw(drawn.editor, 80, 90);
    await gallery.saveOpenAs(file);
    expect(elementCount(file.bytes!)).toBe(2);
    expect(handles.kept.size).toBe(1);
    expect(await storage.files("DiskFiles")).toHaveLength(1);
    expect((await names()).sort()).toEqual(["arch", "arch 2"]);
    expect(drawn.name).toBe("arch 2");
  });

  it("is not undone by renaming the Drawing in the app", async () => {
    await gallery.createDrawing("sketch");
    const file = new FakeFile("arch.excalidraw");
    await gallery.saveOpenAs(file);
    await gallery.close();
    await gallery.renameDrawing("arch", "plan");
    expect(file.name).toBe("arch.excalidraw");
    expect([...handles.kept.values()]).toEqual([file]);
  });
});

/** The Drawing file with one more rectangle, as another editor would have saved it. */
async function withExtraRectangle(bytes: Uint8Array): Promise<Uint8Array> {
  const editor = core.makeEditor();
  editor.load(bytes);
  draw(editor, 120);
  const saved = editor.save();
  editor.free();
  return saved;
}

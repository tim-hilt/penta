import { readFileSync } from "node:fs";
import { beforeAll, beforeEach, describe, expect, it } from "vitest";
import { type Core, type Editor, ExportScope, Tool, loadCore } from "../../core/Core";
import { MemoryStorage } from "../../storage/MemoryStorage";
import { encodePng } from "./PngEncoder";
import { makeImageFile, readDrawing } from "../imagefile/ImageFile";
import { Excalifont } from "../text/Excalifont";
import { drag } from "../testing/Gestures";
import {
  DiskFiles,
  type DrawingPictures,
  type FileHandle,
  type HandleKeeper,
  NotADrawing,
} from "./DiskFiles";
import { DrawingStore } from "./DrawingStore";
import { Gallery } from "./Gallery";
import { Thumbnails } from "./Thumbnails";

const generated = new URL("../../../generated/", import.meta.url);
const font = new Excalifont(
  new Uint8Array(readFileSync(new URL("Excalifont-Regular.ttf", generated))),
);

let core: Core;
beforeAll(async () => {
  core = await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)), font);
});

/** A file outside the app: what a picker hands over, with the permission the browser holds. */
class FakeFile implements FileHandle {
  bytes: Uint8Array | undefined;
  permission = "granted";
  /** What the browser answers when the user is asked. */
  answer = "granted";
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
  async requestPermission() {
    this.permission = this.answer;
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
  async all() {
    return new Map(this.kept);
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

const pixel = () => encodePng({ width: 1, height: 1, rgba: new Uint8Array(4).fill(255) });
/** The Image File of `bytes`, a Drawing. */
async function imageFile(bytes: Uint8Array): Promise<Uint8Array> {
  const png = await pixel();
  return (await makeImageFile(core, { paint: async () => png }, bytes, ExportScope.Scene))!;
}

const identified = (bytes: Uint8Array) => core.drawingWithItemId(bytes, core.newItemId());

const text = (bytes: Uint8Array | undefined) => new TextDecoder().decode(bytes);
const elementCount = (bytes: Uint8Array) => {
  const editor = core.makeEditor();
  editor.load(bytes);
  const count = editor.elementCount();
  editor.free();
  return count;
};

/** The fake picture of a Drawing: a white pixel, or nothing for an empty Drawing. */
let pictures: DrawingPictures;
let painted: number;
let storage: MemoryStorage;
let store: DrawingStore;
let handles: MemoryHandles;
let gallery: Gallery;
beforeEach(async () => {
  storage = new MemoryStorage();
  store = new DrawingStore(storage, core);
  handles = new MemoryHandles();
  painted = 0;
  pictures = {
    paint: async (bytes) => {
      painted++;
      return elementCount(bytes) === 0 ? undefined : pixel();
    },
  };
  const diskFiles = new DiskFiles(store, core, storage, handles, pictures);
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

  it("ties the untied Drawing with the file's Item ID (from another Device), merging both", async () => {
    await store.add(drawing(50), "plan");
    const [{ itemId }] = await store.list();
    const file = new FakeFile(
      "arch.excalidraw",
      await withExtraRectangle(await store.open("plan")),
    );
    await gallery.openFile(file);
    expect(await names()).toEqual(["plan"]);
    expect(gallery.open!.editor.elementCount()).toBe(2);
    expect([...handles.kept.keys()]).toEqual([itemId]);
    expect(core.drawingItemId(file.bytes!)).toBe(itemId);
  });

  it("fails for a file that is no Drawing", async () => {
    await gallery.openFile(new FakeFile("notes.excalidraw", new TextEncoder().encode("hello")));
    expect(gallery.failure).toBeDefined();
    expect(await names()).toEqual([]);
    expect(handles.kept.size).toBe(0);
  });

  it("is refused by the DiskFiles for a file that is no Drawing", async () => {
    const diskFiles = new DiskFiles(store, core, storage, handles, pictures);
    await expect(diskFiles.open(new FakeFile("x", new Uint8Array([1])))).rejects.toThrow(
      NotADrawing,
    );
  });

  it.each(["arch.excalidraw.png", "arch.png", "arch.Excalidraw.PNG"])(
    'reads %s, named "arch"',
    async (name) => {
      const file = new FakeFile(name, await imageFile(drawing(50, 80)));
      await gallery.openFile(file);
      expect(gallery.failure).toBeUndefined();
      expect(await names()).toEqual(["arch"]);
      expect(gallery.open!.editor.elementCount()).toBe(2);
      expect([...handles.kept.values()]).toEqual([file]);
    },
  );

  it("takes the next free name for an Image File", async () => {
    await store.add(drawing(30), "arch");
    await gallery.openFile(new FakeFile("arch.excalidraw.png", await imageFile(drawing(50))));
    expect((await names()).sort()).toEqual(["arch", "arch 2"]);
  });

  it("refuses a PNG with no Drawing, and makes nothing", async () => {
    await gallery.openFile(new FakeFile("photo.png", await pixel()));
    expect(gallery.failure).toBe("“photo.png” has no Drawing in it");
    expect(await names()).toEqual([]);
    expect(handles.kept.size).toBe(0);
  });

  it("opens the Drawing an Image File already is the Disk File of", async () => {
    const file = new FakeFile("arch.excalidraw.png", await imageFile(identified(drawing(50))));
    await gallery.openFile(file);
    await gallery.close();
    await gallery.openFile(file);
    expect(await names()).toEqual(["arch"]);
    expect(gallery.open).toBeDefined();
  });

  it("merges an outside edit to a tied Image File when the page comes back", async () => {
    const first = identified(drawing(50));
    const file = new FakeFile("arch.excalidraw.png", await imageFile(first));
    await gallery.openFile(file);
    expect(gallery.open!.editor.elementCount()).toBe(1);
    file.bytes = await imageFile(await withExtraRectangle(first));
    await gallery.open!.cameToFront();
    expect(gallery.open!.editor.elementCount()).toBe(2);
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
  it("reads an Image File, named after it, untied", async () => {
    await gallery.importFile({
      name: "arch.excalidraw.png",
      bytes: await imageFile(drawing(50, 80)),
    });
    expect(await names()).toEqual(["arch"]);
    expect(gallery.open!.editor.elementCount()).toBe(2);
    expect(handles.kept.size).toBe(0);
  });

  it("refuses a PNG with no Drawing", async () => {
    await gallery.importFile({ name: "photo.png", bytes: await pixel() });
    expect(gallery.failure).toBe("“photo.png” has no Drawing in it");
    expect(await names()).toEqual([]);
  });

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

  it("keeps the Drawing's own name if it is the next free one", async () => {
    await store.add(drawing(30), "arch");
    await gallery.createDrawing("arch");
    await gallery.saveOpenAs(new FakeFile("arch.excalidraw"));
    expect(gallery.open!.name).toBe("arch 2");
    expect((await names()).sort()).toEqual(["arch", "arch 2"]);
  });

  it("onto another Drawing's Disk File that cannot be written keeps that tie", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    await gallery.close();
    file.createWritable = async () => {
      throw new DOMException("locked", "NoModificationAllowedError");
    };
    await gallery.createDrawing("sketch");
    await gallery.saveOpenAs(file);
    expect(gallery.failure).toBeDefined();
    expect([...handles.kept.values()]).toEqual([file]);
    expect(gallery.open!.name).toBe("sketch");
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
    draw(gallery.open!.editor, 50);
    const file = new FakeFile("arch.excalidraw");
    await gallery.saveOpenAs(file);
    await gallery.close();
    await gallery.renameDrawing("arch", "plan");
    expect(file.name).toBe("arch.excalidraw");
    expect([...handles.kept.values()]).toEqual([file]);
  });
});

describe("Image Files as Disk Files", () => {
  const elements = async (file: FileHandle) =>
    elementCount((await readDrawing(core, await bytesOf(file)))!);
  const bytesOf = async (file: FileHandle) =>
    new Uint8Array(await (await file.getFile()).arrayBuffer());
  const edit = async (more = 80) => {
    draw(gallery.open!.editor, more);
    gallery.open!.editorDidChange();
    await gallery.open!.saveNow();
  };

  it("Save As writes the whole Drawing as an Image File", async () => {
    await gallery.createDrawing("sketch");
    draw(gallery.open!.editor, 50, 80);
    const file = new FakeFile("arch.excalidraw.png");
    await gallery.saveOpenAs(file);
    expect(gallery.failure).toBeUndefined();
    expect(await names()).toEqual(["arch"]);
    expect(await elements(file)).toBe(2);
    expect(core.extractDrawing(file.bytes!)).toBeDefined();
  });

  it("gets a new picture when the Scene changes", async () => {
    const file = new FakeFile("arch.excalidraw.png", await imageFile(drawing(50)));
    await gallery.openFile(file);
    const before = file.writes;
    await edit();
    expect(file.writes).toBe(before + 1);
    expect(await elements(file)).toBe(2);
  });

  it("is not written without a Scene change", async () => {
    const file = new FakeFile("arch.excalidraw.png", await imageFile(drawing(50)));
    await gallery.openFile(file);
    const before = file.writes;
    await gallery.open!.saveNow();
    await gallery.open!.cameToFront();
    await gallery.close();
    expect(file.writes).toBe(before);
  });

  it("is not rewritten when only its picture differs", async () => {
    const first = identified(drawing(50));
    const file = new FakeFile("arch.excalidraw.png", await imageFile(first));
    await gallery.openFile(file);
    const before = file.writes;
    const other = await encodePng({ width: 2, height: 2, rgba: new Uint8Array(16).fill(7) });
    file.bytes = (await makeImageFile(
      core,
      { paint: async () => other },
      first,
      ExportScope.Scene,
    ))!;
    await gallery.open!.cameToFront();
    expect(file.writes).toBe(before);
  });

  it("writes a merge of outside edits back with a new picture", async () => {
    await gallery.openFile(new FakeFile("arch.excalidraw.png", await imageFile(drawing(50))));
    const file = [...handles.kept.values()][0] as FakeFile;
    const before = painted;
    const writes = file.writes;
    draw(gallery.open!.editor, 80);
    file.bytes = await imageFile(await withExtraRectangle((await readDrawing(core, file.bytes!))!));
    await gallery.open!.saveNow();
    expect(painted).toBeGreaterThan(before);
    expect(file.writes).toBe(writes + 1);
    expect(await elements(file)).toBe(3);
  });

  it("keeps a .excalidraw Disk File JSON", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    await edit();
    expect(text(file.bytes).startsWith("{")).toBe(true);
    expect(file.name).toBe("arch.excalidraw");
    expect(elementCount(file.bytes!)).toBe(2);
  });

  it("writes a small blank white picture for an empty Drawing", async () => {
    await gallery.createDrawing("sketch");
    const file = new FakeFile("empty.excalidraw.png");
    await gallery.saveOpenAs(file);
    expect(await elements(file)).toBe(0);
    expect(file.bytes!.length).toBeLessThan(1000);
    expect(isPng(file.bytes!)).toBe(true);
  });
});

const isPng = (bytes: Uint8Array) => [0x89, 0x50, 0x4e, 0x47].every((b, i) => bytes[i] === b);

describe("showing the tie", () => {
  it("names the Disk File of the Drawings that have one, for the Gallery's badges", async () => {
    await store.add(drawing(30), "plain");
    await gallery.openFile(new FakeFile("arch.excalidraw", drawing(50)));
    await gallery.close();
    const arch = gallery.drawings.find((e) => e.name === "arch")!;
    const plain = gallery.drawings.find((e) => e.name === "plain")!;
    expect(gallery.diskFileNames.get(arch.itemId!)).toBe("arch.excalidraw");
    expect(gallery.diskFileNames.has(plain.itemId!)).toBe(false);
  });

  it("tells the open Drawing's file and whether the app may write it", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    const drawn = gallery.open!;
    expect(drawn.diskFile).toEqual({ file: "arch.excalidraw", allowed: true });
    file.permission = "prompt";
    await drawn.cameToFront();
    expect(drawn.diskFile).toEqual({ file: "arch.excalidraw", allowed: false });
  });

  it("shows no Disk File for a Drawing without one", async () => {
    await gallery.createDrawing("sketch");
    expect(gallery.open!.diskFile).toBeUndefined();
  });
});

describe("Stop Saving to File", () => {
  it("ends the tie, keeps the Drawing and the file, and drops the Device state", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    const drawn = gallery.open!;
    await gallery.stopSavingOpen();
    expect(drawn.diskFile).toBeUndefined();
    expect(handles.kept.size).toBe(0);
    expect(await storage.files("DiskFiles")).toEqual([]);
    expect(gallery.diskFileNames.size).toBe(0);
    draw(drawn.editor, 80);
    drawn.editorDidChange();
    await drawn.saveNow();
    expect(elementCount(file.bytes!)).toBe(1);
    expect(await names()).toEqual(["arch"]);
  });
});

describe("a lapsed permission", () => {
  it("never blocks editing, and once allowed writes the pending changes", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    const drawn = gallery.open!;
    file.permission = "prompt";
    draw(drawn.editor, 80);
    drawn.editorDidChange();
    await drawn.saveNow();
    expect(elementCount(await store.open("arch"))).toBe(2);
    expect(elementCount(file.bytes!)).toBe(1);
    await drawn.allowSaving();
    expect(elementCount(file.bytes!)).toBe(2);
    expect(drawn.diskFile!.allowed).toBe(true);
  });

  it("stays pending if the user refuses", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    const drawn = gallery.open!;
    file.permission = "prompt";
    file.answer = "denied";
    await drawn.allowSaving();
    expect(drawn.diskFile!.allowed).toBe(false);
    expect(handles.kept.size).toBe(1);
  });
});

describe("a Disk File gone from disk", () => {
  it("ends the tie, keeps the Drawing and tells which file it was, once", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    const drawn = gallery.open!;
    let changed = 0;
    drawn.onDiskFileChange = () => changed++;
    file.bytes = undefined;
    await drawn.cameToFront();
    expect(drawn.diskFile).toBeUndefined();
    expect(changed).toBe(1);
    expect(drawn.takeLostFile()).toBe("arch.excalidraw");
    expect(drawn.takeLostFile()).toBeUndefined();
    expect(handles.kept.size).toBe(0);
    expect(await storage.files("DiskFiles")).toEqual([]);
    expect(await names()).toEqual(["arch"]);
  });

  it("is told when the Drawing is opened", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    await gallery.close();
    file.bytes = undefined;
    await gallery.openDrawing(gallery.drawings[0].id);
    expect(gallery.open!.takeLostFile()).toBe("arch.excalidraw");
    expect(gallery.open!.diskFile).toBeUndefined();
  });
});

describe("deleting a tied Drawing", () => {
  it("leaves the Disk File untouched and drops the tie", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    await gallery.close();
    const before = file.bytes;
    await gallery.deleteDrawing("arch");
    expect(file.bytes).toEqual(before);
    expect(handles.kept.size).toBe(0);
    expect(await storage.files("DiskFiles")).toEqual([]);
    expect(gallery.diskFileNames.size).toBe(0);
  });

  it("drops the tie of a Drawing deleted by Sync, at the next listing", async () => {
    const file = new FakeFile("arch.excalidraw", drawing(50));
    await gallery.openFile(file);
    await gallery.close();
    await store.delete("arch");
    await gallery.reload();
    expect(handles.kept.size).toBe(0);
    expect(file.bytes).toBeDefined();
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

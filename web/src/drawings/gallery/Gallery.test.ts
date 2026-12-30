import { readFileSync } from "node:fs";
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { type Core, Tool, loadCore } from "../../core/Core";
import { FullStorage } from "../../storage/FullStorage";
import { makeTestTypefaces } from "../testing/TestTypefaces";
import { drag } from "../testing/Gestures";
import { DrawingStore } from "./DrawingStore";
import { Gallery } from "./Gallery";
import { Thumbnails } from "./Thumbnails";

const generated = new URL("../../../generated/", import.meta.url);
const sample = readFileSync(new URL("sample.excalidraw", generated));

let core: Core;
beforeAll(async () => {
  core = await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)), makeTestTypefaces());
});

const bytes = (text: string) => new TextEncoder().encode(text);
const emptyDrawing = () => {
  const editor = core.makeEditor();
  const saved = editor.save();
  editor.free();
  return saved;
};

let storage: FullStorage;
let store: DrawingStore;
beforeEach(() => {
  storage = new FullStorage();
  store = new DrawingStore(storage, core);
});

const start = () =>
  Gallery.start(store, core, new Thumbnails(store, { render: async () => undefined }));
const names = (gallery: Gallery) => gallery.drawings.map((entry) => entry.name);

describe("the Gallery", () => {
  it("starts with the stored Drawings and nothing open", async () => {
    await store.save(emptyDrawing(), "one");
    const gallery = await start();
    expect(names(gallery)).toEqual(["one"]);
    expect(gallery.open).toBeUndefined();
  });

  it("starts by removing the caches of Drawings that are gone", async () => {
    await storage.write("Caches/deleted/viewport.json", bytes("{}"));
    await start();
    expect(await storage.folders("Caches")).toEqual([]);
  });

  it("tells its listener about every change", async () => {
    const gallery = await start();
    const changed = vi.fn();
    gallery.onChange = changed;
    await gallery.createDrawing();
    expect(changed).toHaveBeenCalled();
  });
});

describe("opening and leaving", () => {
  it("opening another Drawing saves the one open before", async () => {
    await store.save(emptyDrawing(), "other");
    const gallery = await start();
    const other = gallery.drawings[0].id;
    await gallery.createDrawing("first");
    const first = gallery.open!;
    first.editor.setTool(Tool.Rectangle);
    drag(first.editor, [
      [10, 10],
      [100, 60],
    ]);
    await gallery.openDrawing(other);
    expect(gallery.open?.name).toBe("other");
    const editor = core.makeEditor();
    editor.load(await store.open("first"));
    expect(editor.elementCount()).toBe(1);
    editor.free();
  });

  it("the Drawing asked for last is the one open", async () => {
    await store.save(emptyDrawing(), "a");
    await store.save(emptyDrawing(), "b");
    const gallery = await start();
    const id = (name: string) => gallery.drawings.find((entry) => entry.name === name)!.id;
    await Promise.all([gallery.openDrawing(id("a")), gallery.openDrawing(id("b"))]);
    expect(gallery.open?.name).toBe("b");
  });

  it("going back while a Drawing is still opening leaves it closed", async () => {
    await store.save(emptyDrawing(), "a");
    const gallery = await start();
    const opening = gallery.openDrawing(gallery.drawings[0].id);
    await gallery.close();
    await opening;
    expect(gallery.open).toBeUndefined();
  });

  it("creating a Drawing opens an empty one", async () => {
    const gallery = await start();
    await gallery.createDrawing();
    expect(gallery.open?.name.startsWith("Untitled ")).toBe(true);
    expect(gallery.open?.editor.elementCount()).toBe(0);
    expect(gallery.failure).toBeUndefined();
  });

  it("creating a Drawing with a name opens it under that name, made distinct if taken", async () => {
    const gallery = await start();
    await gallery.createDrawing(" Roadmap ");
    expect(gallery.open?.name).toBe("Roadmap");
    await gallery.close();
    await store.save(emptyDrawing(), "Plan");
    await gallery.createDrawing("Plan");
    expect(gallery.open?.name).toBe("Plan 2");
    await gallery.close();
    await gallery.createDrawing("  ");
    expect(gallery.open?.name.startsWith("Untitled ")).toBe(true);
  });

  it("going back saves the Drawing and lists it", async () => {
    const gallery = await start();
    await gallery.createDrawing();
    const drawing = gallery.open!;
    drawing.editor.setTool(Tool.Rectangle);
    drag(drawing.editor, [
      [10, 10],
      [90, 90],
    ]);
    drawing.editorDidChange();

    await gallery.close();

    expect(gallery.open).toBeUndefined();
    expect(names(gallery)).toEqual([drawing.name]);
    const saved = core.makeEditor();
    saved.load(await store.open(drawing.name));
    expect(saved.elementCount()).toBe(1);
    saved.free();
  });

  it("going back from an empty Drawing removes it from the Gallery", async () => {
    const gallery = await start();
    await gallery.createDrawing();
    await gallery.close();
    expect(gallery.open).toBeUndefined();
    expect(gallery.drawings).toEqual([]);
  });

  it("opening a listed Drawing shows it", async () => {
    await store.save(sample, "sample");
    const gallery = await start();
    await gallery.openDrawing(gallery.drawings[0].id);
    expect(gallery.open?.name).toBe("sample");
    expect(gallery.open?.editor.elementCount()).toBe(8);
  });

  it("knows the Item ID of the open Drawing, created or opened", async () => {
    await store.save(sample, "sample");
    const gallery = await start();
    const id = gallery.drawings[0].id;
    await gallery.openDrawing(id);
    expect(gallery.openId).toBe(id);
    await gallery.close();
    expect(gallery.openId).toBeUndefined();
    await gallery.createDrawing();
    expect(await store.nameOf(gallery.openId!)).toBe(gallery.open?.name);
  });

  it("opens a Drawing by its Item ID after a rename", async () => {
    await store.save(emptyDrawing(), "old");
    const gallery = await start();
    const id = gallery.drawings[0].id;
    await gallery.renameDrawing("old", "new");
    await gallery.openDrawing(id);
    expect(gallery.open?.name).toBe("new");
  });

  it("a Drawing that cannot be opened stays in the Gallery with a failure", async () => {
    await store.save(bytes("not json"), "broken");
    const gallery = await start();
    await gallery.openDrawing("broken");
    expect(gallery.open).toBeUndefined();
    expect(gallery.failure).toBeDefined();
    expect(await store.open("broken")).toEqual(bytes("not json"));
  });
});

describe("leaving a Drawing that cannot be saved", () => {
  let gallery: Gallery;
  let id: string;
  beforeEach(async () => {
    await store.save(emptyDrawing(), "other");
    gallery = await start();
    await gallery.createDrawing("full");
    id = gallery.openId!;
    const { editor } = gallery.open!;
    editor.setTool(Tool.Rectangle);
    drag(editor, [
      [10, 10],
      [100, 60],
    ]);
    storage.full = true;
  });

  const savedElements = async (name: string) => {
    const editor = core.makeEditor();
    editor.load(await store.open(name));
    const count = editor.elementCount();
    editor.free();
    return count;
  };

  it("tells the user, and shows the changes when it is opened again", async () => {
    await gallery.close();
    expect(gallery.open).toBeUndefined();
    expect(gallery.failure).toContain("“full”");

    await gallery.openDrawing(id);
    expect(gallery.open?.editor.elementCount()).toBe(1);

    storage.full = false;
    await gallery.close();
    expect(await savedElements("full")).toBe(1);
  });

  it("keeps the changes too if another Drawing is opened, and saves them once there is space", async () => {
    await gallery.openDrawing(gallery.drawings.find(({ name }) => name === "other")!.id);
    expect(gallery.open?.name).toBe("other");

    storage.full = false;
    await gallery.reload();
    expect(await savedElements("full")).toBe(1);
    // It is let go of then: opening reads the file again.
    await gallery.openDrawing(id);
    expect(gallery.open?.editor.elementCount()).toBe(1);
  });

  it("does not bring it back once it is deleted, here or by Sync", async () => {
    await gallery.close();
    await gallery.deleteDrawing("full");
    storage.full = false;
    await gallery.reload();
    expect(names(gallery)).toEqual(["other"]);

    await gallery.createDrawing("synced");
    gallery.open!.editor.setTool(Tool.Rectangle);
    drag(gallery.open!.editor, [
      [10, 10],
      [100, 60],
    ]);
    storage.full = true;
    await gallery.close();
    await storage.remove("Drawings/synced.excalidraw");
    await gallery.syncDidChange(["synced"]);
    storage.full = false;
    await gallery.reload();
    expect(names(gallery)).toEqual(["other"]);
  });
});

describe("renaming, duplicating and deleting", () => {
  it("a renamed Drawing is listed under its new name", async () => {
    await store.save(emptyDrawing(), "old");
    const gallery = await start();
    await gallery.renameDrawing("old", "new");
    expect(names(gallery)).toEqual(["new"]);
    expect(gallery.failure).toBeUndefined();
  });

  it("renaming to a taken name tells the user and changes nothing", async () => {
    await store.save(bytes("a"), "a");
    await store.save(bytes("b"), "b");
    const gallery = await start();
    await gallery.renameDrawing("a", "b");
    expect(gallery.failure).toContain("“b”");
    expect(new Set(names(gallery))).toEqual(new Set(["a", "b"]));
    expect(await store.open("b")).toEqual(bytes("b"));
  });

  it("renaming to an empty name tells the user", async () => {
    await store.save(emptyDrawing(), "a");
    const gallery = await start();
    await gallery.renameDrawing("a", " ");
    expect(gallery.failure).toBeDefined();
    expect(names(gallery)).toEqual(["a"]);
  });

  it("a duplicate is listed next to the original, and the Gallery stays", async () => {
    await store.save(emptyDrawing(), "plan");
    const gallery = await start();
    await gallery.duplicateDrawing("plan");
    expect(new Set(names(gallery))).toEqual(new Set(["plan", "plan copy"]));
    expect(gallery.open).toBeUndefined();
    expect(gallery.failure).toBeUndefined();
  });

  it("a deleted Drawing is gone", async () => {
    await store.save(emptyDrawing(), "a");
    await store.save(emptyDrawing(), "b");
    const gallery = await start();
    await gallery.deleteDrawing("a");
    expect(names(gallery)).toEqual(["b"]);
    await expect(store.open("a")).rejects.toThrow();
  });

  it("a failed change is cleared by the next successful one", async () => {
    await store.save(emptyDrawing(), "a");
    const gallery = await start();
    await gallery.deleteDrawing("missing");
    expect(gallery.failure).toBeDefined();
    await gallery.duplicateDrawing("a");
    expect(gallery.failure).toBeUndefined();
  });

  it("a failure can be dismissed", async () => {
    const gallery = await start();
    await gallery.deleteDrawing("missing");
    gallery.dismissFailure();
    expect(gallery.failure).toBeUndefined();
  });
});

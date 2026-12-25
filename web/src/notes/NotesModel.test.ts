import { readFileSync } from "node:fs";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { loadCore } from "../core/Core";
import { MemoryStorage } from "../storage/MemoryStorage";
import { NoteFiles } from "./NoteFiles";
import { NotesModel } from "./NotesModel";

const generated = new URL("../../generated/", import.meta.url);
beforeAll(async () => {
  await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)));
});

let storage: MemoryStorage;
let model: NotesModel;
beforeEach(async () => {
  storage = new MemoryStorage();
  model = new NotesModel(await NoteFiles.open(storage));
});

const saved = async () => (await storage.files("Notes")).length;

describe("the Notes list", () => {
  it("opens a new Note with its Title to focus; leaving it empty discards it", async () => {
    model.add();
    const id = model.openId!;
    expect(model.newId).toBe(id);
    expect(model.notes.map((row) => row.id)).toEqual([id]);
    model.open(undefined);
    await model.saving;
    expect(model.notes).toEqual([]);
    expect(model.newId).toBeUndefined();
    expect(await saved()).toBe(0);
  });

  it("tells which Note is opened, once", () => {
    const opened: string[] = [];
    model.onOpened = (id) => opened.push(id);
    model.add();
    const id = model.openId!;
    model.open(id);
    model.open(undefined);
    expect(opened).toEqual([id]);
  });

  it("opens a new Note with the Title given, which keeps it", async () => {
    model.add("  Budget 2025 ");
    const id = model.openId!;
    model.open(undefined);
    await model.saving;
    expect(model.notes.map((row) => [row.id, row.title])).toEqual([[id, "Budget 2025"]]);
  });

  it("saves edits as typed and lists them", async () => {
    model.add();
    const id = model.openId!;
    model.save(id, "A *title*", "- first line\n");
    model.open(undefined);
    await model.saving;
    expect(model.notes.map((row) => [row.title, row.preview])).toEqual([
      ["A *title*", "first line"],
    ]);
    expect(model.note(id)?.body).toBe("- first line\n");
    expect(await saved()).toBe(1);
  });

  it("Deletes a Note, asking first only when its Body has text", async () => {
    model.add();
    const stub = model.openId!;
    model.save(stub, "Stub", "");
    expect(model.confirmsDelete(stub)).toBe(false);
    model.add();
    const written = model.openId!;
    model.save(written, "", "text");
    expect(model.confirmsDelete(written)).toBe(true);
    model.delete(written);
    await model.saving;
    expect(model.openId).toBeUndefined();
    expect(model.notes.map((row) => row.id)).toEqual([stub]);
    expect(await saved()).toBe(1);
  });
});

describe("Tags", () => {
  it("are set in order, listed, kept and known to the app, and Remove leaves them known", async () => {
    model.add();
    const id = model.openId!;
    await model.setTags(id, ["work", "home"]);
    expect(model.note(id)?.tags).toEqual(["work", "home"]);
    await model.setTags(id, ["home", "play"]);
    expect(model.note(id)?.tags).toEqual(["home", "play"]);
    expect(model.notes[0]?.tags).toEqual(["home", "play"]);
    await model.saving;
    const reopened = new NotesModel(await NoteFiles.open(storage));
    expect(reopened.notes[0]?.tags).toEqual(["home", "play"]);
    const known = new TextDecoder().decode((await storage.read("Tags/tags.json"))!);
    expect(known).toContain("work");
    await model.setTags(id, []);
    expect(model.notes[0]?.tags).toEqual([]);
  });

  it("Delete a Tag takes it off every Note", async () => {
    model.add();
    const first = model.openId!;
    model.save(first, "First", "");
    await model.setTags(first, ["work", "home"]);
    model.add();
    const second = model.openId!;
    model.save(second, "Second", "");
    await model.setTags(second, ["work"]);
    model.removeTagEverywhere("work");
    expect(model.note(first)?.tags).toEqual(["home"]);
    expect(model.note(second)?.tags).toEqual([]);
  });

  it("keep a Tag the Tasks added to the shared file", async () => {
    model.add();
    const id = model.openId!;
    await storage.write(
      "Tags/tags.json",
      new TextEncoder().encode('{"tags":{"mine":{"updated":"2020-01-01T00:00:00Z"}}}'),
    );
    await model.setTags(id, ["new"]);
    await model.saving;
    const known = new TextDecoder().decode((await storage.read("Tags/tags.json"))!);
    expect(known).toContain("mine");
    expect(known).toContain("new");
  });
});

describe("Copy Note", () => {
  it("is the Title, then the Body after a blank line", () => {
    model.add();
    const id = model.openId!;
    model.save(id, "Plan", "one\ntwo");
    expect(model.copyText(id)).toBe("Plan\n\none\ntwo");
    model.save(id, "", "one");
    expect(model.copyText(id)).toBe("one");
  });
});

describe("Sync", () => {
  it("closes the open Note that Sync Deleted, and counts the change", async () => {
    model.add();
    const id = model.openId!;
    model.save(id, "Gone", "text");
    await model.saving;
    const syncs = model.syncs;
    await storage.remove(`Notes/${id}.md`);
    await model.syncDidChange();
    expect(model.openId).toBeUndefined();
    expect(model.notes).toEqual([]);
    expect(model.syncs).toBe(syncs + 1);
  });

  it("lists Notes Sync wrote, but not those in a subdirectory", async () => {
    const note = (id: string) =>
      new TextEncoder().encode(`---\nid: ${id}\ntitle: T\nupdated: 2020-01-01T00:00:00Z\n---\n`);
    await storage.write("Notes/aaaaaaaaaaaa.md", note("aaaaaaaaaaaa"));
    await storage.write("Notes/Work/bbbbbbbbbbbb.md", note("bbbbbbbbbbbb"));
    await model.syncDidChange();
    expect(model.notes.map((row) => row.id)).toEqual(["aaaaaaaaaaaa"]);
    await model.saving;
    expect(await storage.files("Notes/Work")).toHaveLength(1);
  });
});

describe("Images", () => {
  const png = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 1, 2]);
  const imagesIn = async () =>
    (await storage.files("Notes")).map((file) => file.name).filter((name) => !name.endsWith(".md"));

  /** A Note showing a new Image, as a pasted picture would. */
  const withImage = () => {
    model.add();
    const id = model.openId!;
    const reference = model.addAttachment(id, png)!;
    model.save(id, "Pic", `![](${reference})\n`);
    return { id, reference };
  };

  it("adds an Image beside the Note, which reads back", async () => {
    const { id, reference } = withImage();
    expect(await model.readAttachment(reference)).toEqual(png);
    await model.saving;
    expect(await imagesIn()).toEqual([reference]);
    expect(model.addAttachment(id, new Uint8Array([1, 2, 3]))).toBeUndefined();
  });

  it("reads an Image after a reopen", async () => {
    const { reference } = withImage();
    await model.saving;
    const reopened = new NotesModel(await NoteFiles.open(storage));
    expect(await reopened.readAttachment(reference)).toEqual(png);
  });

  it("holds no Attachment in memory once it is saved, and still reads and Deletes it", async () => {
    const files = await NoteFiles.open(storage);
    model = new NotesModel(files);
    const { id, reference } = withImage();
    await model.saving;
    expect(files.store.fileBytes(`Notes/${reference}`)).toBeUndefined();
    expect(await model.readAttachment(reference)).toEqual(png);
    model.delete(id);
    await model.saving;
    expect(await imagesIn()).toEqual([]);
  });

  it("reads a Video after a reopen", async () => {
    const mp4 = new Uint8Array([0, 0, 0, 12, ...new TextEncoder().encode("ftypisom")]);
    model.add();
    const reference = model.addAttachment(model.openId!, mp4)!;
    await model.saving;
    const reopened = new NotesModel(await NoteFiles.open(storage));
    expect(reference).toMatch(/\.mp4$/);
    expect(await reopened.readAttachment(reference)).toEqual(mp4);
  });

  it("releases an Image removed from the Body when the Note is left", async () => {
    const { id, reference } = withImage();
    model.save(id, "Pic", "no picture\n");
    await model.saving;
    expect(await imagesIn()).toEqual([reference]);
    model.open(undefined);
    await model.saving;
    expect(await imagesIn()).toEqual([]);
  });

  it("releases an Image the Note started with, and keeps one it still shows", async () => {
    const kept = withImage();
    const dropped = model.addAttachment(kept.id, png)!;
    model.save(kept.id, "Pic", `![](${kept.reference})\n![](${dropped})\n`);
    model.open(undefined);
    model.open(kept.id);
    model.save(kept.id, "Pic", `![](${kept.reference})\n`);
    model.open(undefined);
    await model.saving;
    expect(await imagesIn()).toEqual([kept.reference]);
  });

  it("Deletes a Note's Images with it, unless another Note shows them", async () => {
    const own = withImage();
    const shared = model.addAttachment(own.id, png)!;
    model.save(own.id, "Pic", `![](${own.reference})\n![](${shared})\n`);
    model.add();
    model.save(model.openId!, "Other", `![](${shared})\n`);
    model.delete(own.id);
    await model.saving;
    expect(await imagesIn()).toEqual([shared]);
  });
});

describe("Narrowing to a Tag", () => {
  async function note(title: string, tags: string[]): Promise<string> {
    model.add();
    const id = model.openId!;
    model.save(id, title, "");
    await model.setTags(id, tags);
    return id;
  }

  it("lists the Tags in use, narrows the list and drops back to All Notes once the Tag is gone", async () => {
    expect(model.tagsInUse).toEqual([]);
    const work = await note("A", ["work"]);
    await note("B", ["home"]);
    expect(model.tagsInUse).toEqual(["home", "work"]);
    model.tagFilter = "work";
    expect(model.notes.map((row) => row.id)).toEqual([work]);
    await model.setTags(work, []);
    expect(model.tagFilter).toBeUndefined();
    expect(model.notes).toHaveLength(2);
  });

  it("starts a Note created while narrowed with that Tag", async () => {
    await note("A", ["work"]);
    model.tagFilter = "work";
    model.add();
    expect(model.note(model.openId!)?.tags).toEqual(["work"]);
  });
});

describe("typing", () => {
  let files: NoteFiles;
  let id: string;
  let reads: () => number;
  /** How often the model told that everything, and that only the list, changed. */
  let told: { all: number; list: number };
  const titles = () => model.notes.map((row) => row.title);
  const type = (...texts: string[]) => texts.forEach((title) => model.save(id, title, ""));

  beforeEach(async () => {
    vi.useFakeTimers();
    files = await NoteFiles.open(storage);
    model = new NotesModel(files);
    model.add();
    id = model.openId!;
    await model.saving;
    told = { all: 0, list: 0 };
    // A view reads the list when told.
    model.onChange = () => void (told.all++, titles());
    model.onListChange = () => void (told.list++, titles());
    const read = vi.spyOn(files.store, "notes");
    reads = () => read.mock.calls.length;
  });
  afterEach(() => vi.useRealTimers());

  it("saves at once, but reads the list and tells of it once, when it pauses", async () => {
    for (const text of ["P", "Pl", "Pla", "Plan"]) {
      type(text);
      await vi.advanceTimersByTimeAsync(300);
    }
    expect(told).toEqual({ all: 0, list: 0 });
    expect(reads()).toBe(0);
    const reopened = new NotesModel(await NoteFiles.open(storage));
    expect(reopened.notes[0]?.title).toBe("Plan");

    await vi.advanceTimersByTimeAsync(200);
    expect(told).toEqual({ all: 0, list: 1 });
    expect(reads()).toBe(1);
    expect(titles()).toEqual(["Plan"]);
    await vi.advanceTimersByTimeAsync(5000);
    expect(told.list).toBe(1);
  });

  it("gives whoever asks meanwhile the list as saved", () => {
    type("P", "Plan");
    expect(titles()).toEqual(["Plan"]);
    expect(titles()).toEqual(["Plan"]);
    expect(reads()).toBe(1);
  });

  it("shows the list at once on any other change, and not again", async () => {
    for (const change of [
      () => model.open(undefined),
      () => model.open(id),
      () => model.setTags(id, ["home"]),
      () => model.syncDidChange(),
    ]) {
      told = { all: 0, list: 0 };
      type("Plan");
      await change();
      expect(told).toEqual({ all: 1, list: 0 });
      await vi.advanceTimersByTimeAsync(5000);
      expect(told).toEqual({ all: 1, list: 0 });
    }
  });

  it("tells at once why it could not be saved", async () => {
    vi.spyOn(storage, "write").mockRejectedValue(new Error("The storage is full."));
    type("Plan");
    await vi.advanceTimersByTimeAsync(0);
    expect(model.failure).toBe("The storage is full.");
    expect(told.all).toBe(1);
  });
});

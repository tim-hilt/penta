import { afterEach, expect, it } from "vitest";
import { OpfsStorage } from "./OpfsStorage";

const storage = OpfsStorage.open();
const folder = "OpfsStorageTest";
const encode = (text: string) => new TextEncoder().encode(text);
afterEach(() => storage.remove(folder));

it("tells one stamp when writing, listing and asking for a file, and the bytes that go with it", async () => {
  const written = await storage.write(`${folder}/a/x.md`, encode("text"));
  expect(written.size).toBe(4);
  expect(await storage.files(`${folder}/a`)).toEqual([{ name: "x.md", ...written }]);
  const file = (await storage.file(`${folder}/a/x.md`))!;
  expect({ modified: file.modified, size: file.size }).toEqual(written);
  expect(await file.bytes()).toEqual(encode("text"));
});

it("gives each of several writes at once the stamp of its own bytes", async () => {
  const texts = Array.from({ length: 20 }, (_, i) => "x".repeat(i + 1));
  const stamps = await Promise.all(texts.map((t) => storage.write(`${folder}/x.md`, encode(t))));
  expect(stamps.map(({ size }) => size)).toEqual(texts.map((t) => t.length));
});

it("lists every file of a large folder, and none of a missing one", async () => {
  const names = Array.from({ length: 50 }, (_, i) => `${i}.md`);
  await Promise.all(names.map((name) => storage.write(`${folder}/${name}`, encode(name))));
  const listed = (await storage.files(folder)).map((file) => file.name);
  expect(listed.toSorted()).toEqual(names.toSorted());
  expect((await storage.names(folder)).toSorted()).toEqual(names.toSorted());
  expect(await storage.files(`${folder}/none`)).toEqual([]);
  expect(await storage.file(`${folder}/none/x.md`)).toBeUndefined();
  await storage.remove(`${folder}/none/x.md`);
});

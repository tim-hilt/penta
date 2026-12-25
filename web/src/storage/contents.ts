import type { FileStorage } from "./FileStorage";

/** Whether both hold the same bytes. */
export function sameBytes(a: Uint8Array, b: Uint8Array): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  // Many megabytes at times: four bytes at once, where both start on a word.
  const words = a.byteOffset % 4 === 0 && b.byteOffset % 4 === 0 ? a.length >> 2 : 0;
  const wordsOfA = new Uint32Array(a.buffer, words && a.byteOffset, words);
  const wordsOfB = new Uint32Array(b.buffer, words && b.byteOffset, words);
  for (let i = 0; i < words; i++) if (wordsOfA[i] !== wordsOfB[i]) return false;
  for (let i = words * 4; i < a.length; i++) if (a[i] !== b[i]) return false;
  return true;
}

/** Whether the file at `path` holds `expected`; for none, whether there is no such file. */
export async function holds(
  storage: FileStorage,
  path: string,
  expected: Uint8Array | undefined,
): Promise<boolean> {
  const file = await storage.file(path);
  if (!file || !expected) return !file && !expected;
  return file.size === expected.length && sameBytes(await file.bytes(), expected);
}

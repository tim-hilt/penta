import { expect, it } from "vitest";
import { sameBytes } from "./contents";

const counting = (length: number) => Uint8Array.from({ length }, (_, i) => i * 7);

it("finds a difference at any place, wherever the bytes start in their buffer", () => {
  for (const length of [0, 1, 3, 4, 9]) {
    for (const start of [0, 1, 4]) {
      const a = counting(length);
      const b = new Uint8Array(start + length).subarray(start);
      b.set(a);
      expect(sameBytes(a, b)).toBe(true);
      expect(sameBytes(b, a)).toBe(true);
      for (let at = 0; at < length; at++) {
        b[at] ^= 1;
        expect(sameBytes(a, b), `${at} of ${length}`).toBe(false);
        b[at] ^= 1;
      }
    }
  }
  expect(sameBytes(counting(3), counting(4))).toBe(false);
});

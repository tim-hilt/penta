import { readFileSync } from "node:fs";
import { Typefaces } from "../text/Typeface";

const read = (path: string) => new Uint8Array(readFileSync(new URL(path, import.meta.url)));

/** The bundled typefaces, read from disk, for tests that run in Node. */
export const testFiles = {
  handDrawn: read("../../../generated/Excalifont-Regular.ttf"),
  normal: read("../../../fonts/Inter.ttf"),
  code: read("../../../fonts/Hack-Regular.ttf"),
};

export const makeTestTypefaces = () => new Typefaces(testFiles);

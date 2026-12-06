// Regenerates excalidraw-embedded.png: drawing.min.excalidraw embedded the way
// excalidraw.com's "Embed scene" does (`encode` with bstring + compression,
// `encodePngMetadata` at the reference commit): the document deflated as zlib,
// as a byte string in a JSON envelope, in a `tEXt` chunk as Latin-1.
//
// Run: node crates/drawing/tests/fixtures/generate-image-fixture.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { deflateSync, crc32 } from "node:zlib";

const dir = dirname(fileURLToPath(import.meta.url));
const document = readFileSync(join(dir, "drawing.min.excalidraw"), "utf8");
const encoded = [...deflateSync(Buffer.from(document, "utf8"))]
  .map((b) => String.fromCharCode(b))
  .join("");
const envelope = JSON.stringify({ version: "1", encoding: "bstring", compressed: true, encoded });

const chunk = (type, data) => {
  const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([length, body, crc]);
};
const ihdr = Buffer.alloc(13);
ihdr.writeUInt32BE(1, 0);
ihdr.writeUInt32BE(1, 4);
ihdr.set([8, 0, 0, 0, 0], 8);
const png = Buffer.concat([
  Buffer.from("89504e470d0a1a0a", "hex"),
  chunk("IHDR", ihdr),
  chunk("tEXt", Buffer.concat([Buffer.from("application/vnd.excalidraw+json\0", "latin1"), Buffer.from(envelope, "latin1")])),
  chunk("IDAT", deflateSync(Buffer.from([0, 255]))),
  chunk("IEND", Buffer.alloc(0)),
]);
writeFileSync(join(dir, "excalidraw-embedded.png"), png);

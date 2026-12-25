import { beforeAll, describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { loadCore } from "../../core/Core";
import { Excalifont } from "../text/Excalifont";
import { colorName, displayColor, isTransparent } from "./ColorPalette";

// The palette is the core's, so the wasm is loaded.
beforeAll(async () => {
  const generated = new URL("../../../generated/", import.meta.url);
  const font = new Excalifont(
    new Uint8Array(readFileSync(new URL("Excalifont-Regular.ttf", generated))),
  );
  await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)), font);
});

describe("the colour palette", () => {
  it("names a palette colour, and any other by its hex code", () => {
    expect(colorName("#1e1e1e")).toBe("Black");
    expect(colorName("#ff8787")).toBe("Red, shade 3");
    expect(colorName("#12345F")).toBe("Colour #12345f");
  });

  it("knows the colours that draw nothing", () => {
    for (const color of ["transparent", "#fff0", "#ff000000"]) {
      expect(isTransparent(color), color).toBe(true);
    }
    for (const color of ["#fff", "#ffff", "#ff0000", "#ff000080"]) {
      expect(isTransparent(color), color).toBe(false);
    }
  });

  it("shows the plain colour in light mode and the core's dark colour in dark mode", () => {
    expect(displayColor("#1e1e1e", false)).toBe("#1e1e1e");
    expect(displayColor("transparent", false)).toBe("transparent");
    expect(displayColor("#1e1e1e", true)).not.toBe("#1e1e1e");
  });
});

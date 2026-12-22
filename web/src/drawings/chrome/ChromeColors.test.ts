import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { loadCore } from "../../core/Core";
import { applyChromeColors, chromeColors } from "./ChromeColors";

const generated = new URL("../../../generated/", import.meta.url);
beforeAll(async () => {
  await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)));
});

const green = "#2d6a4f";

/** The chrome's colours in the two appearances, with the default Accent Color and a picked one. */
describe("the chrome's colours", () => {
  it("are white islands in Light and dark grey in Dark", () => {
    expect(chromeColors(false, green)["--island-fill"]).toBe("#ffffff");
    expect(chromeColors(true, green)["--island-fill"]).toBe("#232329");
  });

  it("keep their light checked colours and use the dark accent's in Dark", () => {
    const light = chromeColors(false, green);
    const dark = chromeColors(true, green);
    expect([light["--checked-fill"], light["--checked-ink"]]).toEqual(["#d8f3dc", "#081c15"]);
    expect([dark["--checked-fill"], dark["--checked-ink"]]).toEqual(["#1b4332", "#d8f3dc"]);
  });

  it("have forest green as the accent in both", () => {
    expect(chromeColors(false, green)["--accent"]).toBe("#2d6a4f");
    expect(chromeColors(true, green)["--accent"]).toBe("#74c69d");
  });

  it("show a picked accent darker in Light and lighter in Dark where it would not read well", () => {
    const yellow = "#ffd43b";
    expect(chromeColors(true, yellow)["--accent"]).toBe(yellow);
    expect(chromeColors(false, yellow)["--accent"]).not.toBe(yellow);
    const navy = "#1b2a6b";
    expect(chromeColors(false, navy)["--accent"]).toBe(navy);
    expect(chromeColors(true, navy)["--accent"]).not.toBe(navy);
  });

  it("keep the neutral colours whatever the accent", () => {
    for (const property of ["--island-fill", "--control-ink", "--input-fill"])
      expect(chromeColors(false, "#d6336c")[property]).toBe(chromeColors(false, green)[property]);
  });

  it("are the same set of colours in both appearances", () => {
    expect(Object.keys(chromeColors(true, green))).toEqual(Object.keys(chromeColors(false, green)));
  });

  it("are applied to an element as custom properties, with the colour scheme", () => {
    const set = new Map<string, string>();
    applyChromeColors(
      { style: { setProperty: (k: string, v: string) => set.set(k, v) } },
      true,
      green,
    );
    expect(set.get("--island-fill")).toBe("#232329");
    expect(set.get("color-scheme")).toBe("dark");
  });
});

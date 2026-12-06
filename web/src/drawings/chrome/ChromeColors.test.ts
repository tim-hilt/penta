import { describe, expect, it } from "vitest";
import { applyChromeColors, chromeColors } from "./ChromeColors";

/** The chrome's colours in the two appearances: Penta's hand-picked light and dark values. A port of the Swift `ChromeColorsTests`. */
describe("the chrome's colours", () => {
  it("are white islands in Light and dark grey in Dark", () => {
    expect(chromeColors(false)["--island-fill"]).toBe("#ffffff");
    expect(chromeColors(true)["--island-fill"]).toBe("#232329");
  });

  it("keep their light checked colours and use the dark accent's in Dark", () => {
    const light = chromeColors(false);
    const dark = chromeColors(true);
    expect([light["--checked-fill"], light["--checked-ink"]]).toEqual(["#d8f3dc", "#081c15"]);
    expect([dark["--checked-fill"], dark["--checked-ink"]]).toEqual(["#1b4332", "#d8f3dc"]);
  });

  it("have forest green as the accent in both", () => {
    expect(chromeColors(false)["--accent"]).toBe("#2d6a4f");
    expect(chromeColors(true)["--accent"]).toBe("#74c69d");
  });

  it("are the same set of colours in both appearances", () => {
    expect(Object.keys(chromeColors(true))).toEqual(Object.keys(chromeColors(false)));
  });

  it("are applied to an element as custom properties, with the colour scheme", () => {
    const set = new Map<string, string>();
    applyChromeColors({ style: { setProperty: (k: string, v: string) => set.set(k, v) } }, true);
    expect(set.get("--island-fill")).toBe("#232329");
    expect(set.get("color-scheme")).toBe("dark");
  });
});

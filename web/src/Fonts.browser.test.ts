import indexHtml from "../index.html?raw";
import "./fonts.css";
import { afterEach, describe, expect, it } from "vitest";

const style = document.createElement("style");
afterEach(() => style.remove());

describe("the UI's font", () => {
  it("is Inter at every weight the UI uses, once loaded", async () => {
    style.textContent = [...indexHtml.matchAll(/<style>([\s\S]*?)<\/style>/g)]
      .map((m) => m[1])
      .join("");
    document.head.append(style);
    const text = document.createElement("p");
    text.textContent = "Inbox";
    document.body.append(text);

    const weights = [400, 500, 600, 700];
    await Promise.all(weights.map((w) => document.fonts.load(`${w} 16px Inter`)));

    expect(getComputedStyle(text).fontFamily).toMatch(/^"?Inter"?, /);
    for (const w of weights) expect(document.fonts.check(`${w} 16px Inter`)).toBe(true);
    // One file serves them all.
    const faces = [...document.fonts].filter((f) => f.family.replaceAll('"', "") === "Inter");
    expect(faces).toHaveLength(1);
    expect(faces[0].status).toBe("loaded");
    text.remove();
  });
});

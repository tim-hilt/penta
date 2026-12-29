import indexHtml from "../index.html?raw";
import "./fonts.css";
import wasmUrl from "../generated/penta_web_bg.wasm?url";
import { loadCore } from "./core/Core";
import { DescriptionField } from "./tasks/DescriptionField";
import { titleNodes } from "./tasks/TitleText";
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

describe("code", () => {
  const sized = (el: Element) => getComputedStyle(el).fontSize;
  const family = (el: Element) => getComputedStyle(el).fontFamily;

  it("is Hack at the size of its text, inline, fenced and in a Title", async () => {
    await loadCore(fetch(wasmUrl));
    style.textContent = [...indexHtml.matchAll(/<style>([\s\S]*?)<\/style>/g)]
      .map((m) => m[1])
      .join("");
    document.head.append(style);
    const title = document.createElement("p");
    title.append(...titleNodes("a `b` c"));
    const field = new DescriptionField("a `b` c\n```\nd\n```");
    document.body.append(title, field.element);
    await document.fonts.load("16px Hack");

    const codes = [
      title.querySelector(".md-code")!,
      field.element.querySelector(".md-code")!,
      field.element.querySelector(".md-fence")!,
    ];
    for (const code of codes) {
      expect(family(code)).toMatch(/^"?Hack"?, /);
      expect(sized(code)).toBe(sized(code.parentElement!));
    }
    expect(document.fonts.check("16px Hack")).toBe(true);
    title.remove();
    field.element.remove();
  });
});

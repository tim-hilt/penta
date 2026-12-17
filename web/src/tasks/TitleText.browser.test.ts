import { beforeAll, describe, expect, it } from "vitest";
import { loadCore } from "../core/Core";
import wasmUrl from "../../generated/penta_web_bg.wasm?url";
import { type LinkLook, titleNodes } from "./TitleText";

beforeAll(async () => {
  await loadCore(fetch(wasmUrl));
});

describe("titleNodes", () => {
  const html = (title: string, look?: LinkLook) => {
    const host = document.createElement("div");
    host.append(...titleNodes(title, look));
    return host.innerHTML;
  };

  it("emits an anchor with its page for a clickable link, markers apart", () => {
    expect(html("a [b](https://x.y) c", "clickable")).toBe(
      'a <span class="md-marker">[</span><a class="md-link" data-href="https://x.y">b</a>' +
        '<span class="md-marker">](https://x.y)</span> c',
    );
  });

  it("emits an anchor without a page for an underlined link, and only markers for a plain one", () => {
    expect(html("[b](u)", "underlined")).toContain('<a class="md-link">b</a>');
    expect(html("[b](u)")).not.toContain("<a");
    expect(html("[b](u)")).toContain("md-marker");
  });

  it("takes a bare address as a link without markers", () => {
    expect(html("https://x.y", "clickable")).toBe(
      '<a class="md-link" data-href="https://x.y">https://x.y</a>',
    );
    expect(html("https://x.y")).toBe("https://x.y");
  });
});

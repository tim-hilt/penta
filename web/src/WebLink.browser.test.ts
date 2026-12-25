import { afterEach, describe, expect, it, vi } from "vitest";
import { openWebLink } from "./WebLink";

afterEach(() => vi.restoreAllMocks());

/** Clicks a link to `href` and returns what was opened. */
function click(href: string) {
  const opened = vi.spyOn(window, "open").mockReturnValue(null);
  opened.mockClear();
  const link = document.createElement("a");
  link.dataset.href = href;
  link.addEventListener("click", (event) => openWebLink(event));
  document.body.append(link);
  link.click();
  link.remove();
  return opened.mock.calls.map(([url]) => url);
}

describe("openWebLink", () => {
  it("opens web and mail links", () => {
    expect(click("https://example.com/")).toEqual(["https://example.com/"]);
    expect(click("mailto:a@example.com")).toEqual(["mailto:a@example.com"]);
  });

  it("never opens a link that would run a script, however it is spelled", () => {
    for (const href of ["javascript:alert(1)", " JavaScript:alert(1)", "data:text/html,x"]) {
      expect(click(href)).toEqual([]);
    }
  });
});

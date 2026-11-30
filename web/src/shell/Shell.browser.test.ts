import indexHtml from "../../index.html?raw";
import { page, userEvent } from "vitest/browser";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Navigation } from "../navigation/Navigation";
import type { SettingsView } from "../settings/SettingsView";
import { Shell } from "./Shell";

const style = document.createElement("style");
let shell: Shell;
let opened: number;

beforeEach(() => {
  style.textContent = [...indexHtml.matchAll(/<style>([\s\S]*?)<\/style>/g)]
    .map((m) => m[1])
    .join("");
  document.head.append(style);
  shell = new Shell(
    { selected: "tasks", settings: undefined } as Navigation,
    { element: document.createElement("div"), update() {} } as unknown as SettingsView,
  );
  opened = 0;
  shell.openCommandMenu = () => opened++;
  document.body.append(shell.element);
});

afterEach(async () => {
  shell.element.remove();
  style.remove();
  await page.viewport(414, 896);
});

const visible = (selector: string) => {
  const element = shell.element.querySelector<HTMLElement>(selector)!;
  return element.getClientRects().length > 0;
};

describe("Shell", () => {
  it("opens the Command Menu from the sidebar's field on a wide screen", async () => {
    await page.viewport(1000, 700);
    expect(visible(".shell-find")).toBe(true);
    expect(visible(".shell-search")).toBe(false);
    await userEvent.click(shell.element.querySelector(".shell-find")!);
    expect(opened).toBe(1);
  });

  it("opens the Command Menu from a button in the top bar at phone widths", async () => {
    await page.viewport(400, 800);
    expect(visible(".shell-find")).toBe(false);
    expect(visible(".shell-search")).toBe(true);
    await userEvent.click(shell.element.querySelector(".shell-search")!);
    expect(opened).toBe(1);
  });
});

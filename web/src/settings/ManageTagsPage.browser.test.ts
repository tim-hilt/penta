import { userEvent } from "vitest/browser";
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { loadCore } from "../core/Core";
import wasmUrl from "../../generated/penta_web_bg.wasm?url";
import type { TasksModel } from "../tasks/TasksModel";
import { ManageTagsPage } from "./ManageTagsPage";

beforeAll(async () => {
  await loadCore(fetch(wasmUrl));
});

describe("renaming a Tag on the Manage Tags page", () => {
  const names = ["home", "work"];
  const renameTag = vi.fn((_old: string, _new: string) => true);
  const model = {
    get allTags() {
      return names.map((name) => ({ name, relevance: 0 }));
    },
    canRenameTag: (old: string, name: string) =>
      name !== old && name !== "" && !names.includes(name),
    renameTag,
  } as unknown as TasksModel;

  beforeEach(() => {
    document.body.replaceChildren();
    renameTag.mockClear();
    const page = new ManageTagsPage(model, () => {});
    document.body.append(page.element);
    page.show();
  });

  const open = async () => {
    await userEvent.click(document.querySelector<HTMLElement>("[aria-label='Rename work']")!);
    const dialog = document.querySelector<HTMLDialogElement>("dialog")!;
    const input = dialog.querySelector<HTMLInputElement>("input")!;
    const confirm = dialog.querySelector<HTMLButtonElement>(".tasks-confirm")!;
    return { dialog, input, confirm };
  };

  it("opens with the name filled in and Rename off", async () => {
    const { input, confirm } = await open();
    expect(input.value).toBe("work");
    expect(confirm.disabled).toBe(true);
  });

  it("turns Rename on for a new name, off for empty, unchanged or existing ones", async () => {
    const { input, confirm } = await open();
    await userEvent.fill(input, "job");
    expect(confirm.disabled).toBe(false);
    for (const name of ["", "work", "home"]) {
      await userEvent.fill(input, name);
      expect(confirm.disabled).toBe(true);
    }
  });

  it("refuses forbidden characters as you type", async () => {
    const { input } = await open();
    await userEvent.fill(input, "a b&c");
    expect(input.value).toBe("abc");
  });

  it("renames on Rename and closes", async () => {
    const { dialog, input, confirm } = await open();
    await userEvent.fill(input, "job");
    await userEvent.click(confirm);
    expect(renameTag).toHaveBeenCalledWith("work", "job");
    expect(dialog.isConnected).toBe(false);
  });

  it("changes nothing on Cancel", async () => {
    const { dialog, input } = await open();
    await userEvent.fill(input, "job");
    await userEvent.click(
      [...dialog.querySelectorAll("button")].find((b) => b.textContent === "Cancel")!,
    );
    expect(renameTag).not.toHaveBeenCalled();
    expect(dialog.isConnected).toBe(false);
  });
});

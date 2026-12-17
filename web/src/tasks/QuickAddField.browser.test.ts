import { beforeAll, expect, it } from "vitest";
import { TaskQuickAdd, loadCore } from "../core/Core";
import wasmUrl from "../../generated/penta_web_bg.wasm?url";
import { QuickAddField } from "./QuickAddField";
import type { TasksModel } from "./TasksModel";
import { selectRange, selectionOffsets } from "./TextCaret";

beforeAll(async () => {
  await loadCore(fetch(wasmUrl));
});

it("ignores a pasted picture, which would be no text", async () => {
  const quickAdd = new TaskQuickAdd();
  const field = new QuickAddField({ allTags: [] } as unknown as TasksModel, quickAdd);
  document.body.append(field.element);
  field.focus();
  const data = new DataTransfer();
  data.items.add(new File([new Uint8Array([0x89, 0x50])], "picture", { type: "image/png" }));
  field.element.dispatchEvent(
    new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }),
  );
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(field.title).toBe("");
  field.element.remove();
});

it("puts the caret at the end of a prefilled text", () => {
  const quickAdd = new TaskQuickAdd();
  quickAdd.replace(0, 0, "@bug ");
  const field = new QuickAddField({ allTags: [] } as unknown as TasksModel, quickAdd);
  document.body.append(field.element);
  field.focus();
  const editor = field.element.querySelector<HTMLElement>(".tasks-quick-input")!;
  expect(selectionOffsets(editor)).toEqual({ start: 5, end: 5 });
  field.element.remove();
});

it("highlights Due date Shortcuts with their meaning and an Ignore button", () => {
  const quickAdd = new TaskQuickAdd();
  quickAdd.replace(0, 0, "Call mom tom 14:00 ");
  const field = new QuickAddField({ allTags: [] } as unknown as TasksModel, quickAdd);
  document.body.append(field.element);
  const marks = [...field.element.querySelectorAll("mark")];
  expect(marks.map((m) => m.getAttribute("aria-label"))).toEqual([
    "tom, Due tomorrow",
    "14:00, Due time",
  ]);
  const ignores = [...field.element.querySelectorAll("button")].map((b) => b.textContent);
  expect(ignores).toEqual(["Ignore tom, Due tomorrow", "Ignore 14:00, Due time"]);
  field.element.remove();
});

it("turns the selected text into a link on pasting an address", () => {
  const quickAdd = new TaskQuickAdd();
  quickAdd.replace(0, 0, "see here");
  const field = new QuickAddField({ allTags: [] } as unknown as TasksModel, quickAdd);
  document.body.append(field.element);
  field.focus();
  const editor = field.element.querySelector<HTMLElement>(".tasks-quick-input")!;
  selectRange(editor, 4, 8);
  const data = new DataTransfer();
  data.setData("text/plain", "https://x.y");
  const paste = new ClipboardEvent("paste", {
    clipboardData: data,
    bubbles: true,
    cancelable: true,
  });
  editor.dispatchEvent(paste);
  expect(paste.defaultPrevented).toBe(true);
  expect(quickAdd.text()).toBe("see [here](https://x.y)");
  expect(selectionOffsets(editor)).toEqual({ start: 23, end: 23 });
  field.element.remove();
});

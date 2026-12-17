import { beforeAll, expect, it } from "vitest";
import { loadCore } from "../core/Core";
import wasmUrl from "../../generated/penta_web_bg.wasm?url";
import { selectRange } from "../tasks/TextCaret";
import { TitleField } from "./TitleField";

beforeAll(async () => {
  await loadCore(fetch(wasmUrl));
});

it("turns the selected text into a link on pasting an address, and reports the change", () => {
  let changes = 0;
  const field = new TitleField("see here", { change: () => changes++, submit: () => {} });
  document.body.append(field.element);
  field.focus();
  selectRange(field.element, 4, 8);
  const data = new DataTransfer();
  data.setData("text/plain", "https://x.y");
  const paste = new ClipboardEvent("paste", {
    clipboardData: data,
    bubbles: true,
    cancelable: true,
  });
  field.element.dispatchEvent(paste);
  expect(paste.defaultPrevented).toBe(true);
  expect(field.value).toBe("see [here](https://x.y)");
  expect(changes).toBe(1);
  field.element.remove();
});

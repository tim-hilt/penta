import { beforeAll, expect, it } from "vitest";
import wasmUrl from "../../generated/penta_web_bg.wasm?url";
import { loadCore } from "../core/Core";
import { AccentColor } from "./AccentColor";
import { accentColorPicker } from "./AccentColorPicker";

beforeAll(async () => {
  await loadCore(fetch(wasmUrl));
});

it("applies a colour while it is picked, and Reset brings the default back", () => {
  const values = new Map<string, string>();
  const accent = new AccentColor({
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
  });
  const picker = accentColorPicker(accent);
  const input = picker.querySelector("input")!;
  const reset = picker.querySelector("button")!;
  expect([input.value, reset.disabled]).toEqual(["#2d6a4f", true]);

  input.value = "#d6336c";
  input.dispatchEvent(new Event("input"));
  expect([accent.color, reset.disabled]).toEqual(["#d6336c", false]);

  reset.click();
  expect([accent.color, input.value, reset.disabled]).toEqual(["#2d6a4f", "#2d6a4f", true]);
});

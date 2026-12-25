import { describe, expect, it, vi } from "vitest";
import { FindBar } from "./FindBar";

describe("the Find bar", () => {
  it("steps on Return, but not on the Return that ends an IME composition", () => {
    const step = vi.fn();
    const bar = new FindBar({ query() {}, step, close() {} });
    const field = bar.element.querySelector("input")!;
    const press = (isComposing: boolean) =>
      field.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", isComposing }));
    press(true);
    expect(step).not.toHaveBeenCalled();
    press(false);
    expect(step).toHaveBeenCalledWith(1);
  });
});

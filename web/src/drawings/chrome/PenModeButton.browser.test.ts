import { describe, expect, it } from "vitest";
import { PenModeButton } from "./PenModeButton";

describe("PenModeButton", () => {
  const mode = { detected: false, on: false, changes: 0 };
  const button = new PenModeButton(
    {
      detected: () => mode.detected,
      on: () => mode.on,
      set: (on) => (mode.on = on),
    },
    16,
    () => mode.changes++,
  );
  document.body.append(button.element);

  it("is hidden until a pen was used", () => {
    button.update();
    expect(button.element.hidden).toBe(true);
  });

  it("shows whether Pen-only drawing is on and switches it", () => {
    mode.detected = mode.on = true;
    button.update();
    expect(button.element.hidden).toBe(false);
    expect(button.element.getAttribute("aria-label")).toBe("Pen-only drawing");
    expect(button.element.getAttribute("aria-pressed")).toBe("true");

    button.element.click();
    expect(mode.on).toBe(false);
    expect(mode.changes).toBe(1);
    button.update();
    expect(button.element.getAttribute("aria-pressed")).toBe("false");
    expect(button.element.hidden).toBe(false);
  });
});

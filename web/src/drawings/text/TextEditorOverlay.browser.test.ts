import { expect, it, vi } from "vitest";
import { Font, TextAlign } from "../../core/Core";
import { TextEditorOverlay } from "./TextEditorOverlay";

it("ends the editing on Escape, but not on the Escape of an IME composition", () => {
  const overlay = new TextEditorOverlay();
  overlay.onEnd = vi.fn();
  const editor = {
    text: "Hello",
    x: 0,
    y: 0,
    width: 50,
    height: 25,
    fontSize: 20,
    lineHeight: 1.25,
    font: Font.HandDrawn,
    align: TextAlign.Left,
    color: 0xff,
    opacity: 1,
    angle: 0,
    zoom: 1,
    fixedWidth: false,
  };
  overlay.show(editor, document.body);
  const press = (init: KeyboardEventInit) =>
    document
      .querySelector(".text-view")!
      .dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", ...init }));
  press({ isComposing: true });
  press({ keyCode: 229 });
  expect(overlay.onEnd).not.toHaveBeenCalled();
  press({});
  expect(overlay.onEnd).toHaveBeenCalledOnce();
  overlay.hide();
});

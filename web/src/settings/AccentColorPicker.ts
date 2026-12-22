import { button, make } from "../Dom";
import type { AccentColor } from "./AccentColor";

/**
 * The Accent Color fieldset of Settings: the browser's colour input, which
 * applies while the user is picking, and Reset.
 */
export function accentColorPicker(accent: AccentColor): HTMLFieldSetElement {
  const input = make("input", "");
  input.type = "color";
  input.setAttribute("aria-label", "Accent Color");
  input.addEventListener("input", () => (accent.color = input.value));
  const reset = button("manage-tags-button", "Reset", () => accent.reset());
  const show = () => {
    input.value = accent.color;
    reset.disabled = accent.isDefault;
  };
  accent.subscribe(show);
  show();
  return make("fieldset", "settings-group", [
    make("legend", "", ["Accent Color"]),
    make("div", "accent-color", [input, reset]),
  ]);
}

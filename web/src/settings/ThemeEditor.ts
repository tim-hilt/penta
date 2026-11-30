import { button, make } from "../Dom";
import type { Theme, Variant } from "./Theme";

/**
 * Edits a copy of a Theme: its name and four colours with native colour
 * inputs, both variants previewed side by side. Every change is passed to
 * `onChange` at once (live apply); Done hands over the result, Cancel only
 * tells. No contrast figures are shown: the user judges.
 */
export class ThemeEditor {
  readonly element: HTMLElement;
  private draft: Theme;
  private readonly initialName: string;
  private readonly previews = {
    light: make("div", "theme-preview"),
    dark: make("div", "theme-preview"),
  };

  constructor(
    theme: Theme,
    private readonly handlers: {
      onChange: (draft: Theme) => void;
      onDone: (draft: Theme) => void;
      onCancel: () => void;
    },
  ) {
    this.draft = theme;
    this.initialName = theme.name;
    const name = make("input", "theme-name");
    name.type = "text";
    name.value = theme.name;
    name.setAttribute("aria-label", "Name");
    name.addEventListener("input", () => this.change({ name: name.value }));

    this.element = make("div", "theme-editor", [
      name,
      make("div", "theme-previews", [this.previews.light, this.previews.dark]),
      make("div", "theme-pickers", [
        this.picker("Light background", "light", "background"),
        this.picker("Light text", "light", "text"),
        this.picker("Dark background", "dark", "background"),
        this.picker("Dark text", "dark", "text"),
      ]),
      make("div", "theme-editor-actions", [
        button("", "Cancel", () => handlers.onCancel()),
        button("primary", "Done", () => handlers.onDone(this.done())),
      ]),
    ]);
    this.paint();
  }

  private picker(label: string, mode: "light" | "dark", part: keyof Variant): HTMLLabelElement {
    const input = make("input", "");
    input.type = "color";
    input.value = this.draft[mode][part];
    input.addEventListener("input", () =>
      this.change({ [mode]: { ...this.draft[mode], [part]: input.value } }),
    );
    return make("label", "", [label, input]);
  }

  /** The result: a blank name becomes the one the editor opened with. */
  private done(): Theme {
    return this.draft.name.trim() ? this.draft : { ...this.draft, name: this.initialName };
  }

  private change(changes: Partial<Theme>): void {
    this.draft = { ...this.draft, ...changes };
    this.paint();
    this.handlers.onChange(this.draft);
  }

  private paint(): void {
    for (const mode of ["light", "dark"] as const) {
      const preview = this.previews[mode];
      preview.textContent = this.draft.name.trim() || "Name";
      preview.style.background = this.draft[mode].background;
      preview.style.color = this.draft[mode].text;
    }
  }
}

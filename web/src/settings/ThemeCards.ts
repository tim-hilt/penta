import { button, make } from "../Dom";
import type { Appearance } from "./Appearance";
import type { Theme } from "./Theme";
import { ThemeEditor } from "./ThemeEditor";
import type { ThemeSetting } from "./ThemeSetting";

/**
 * The Theme fieldset of Settings: one Preview card per Theme, provided ones
 * first, as a radio group, then a "+" card. A card shows the Theme's background
 * with its name in its text colour, in the variant now in effect. Choosing a
 * card applies the Theme at once; the cards follow the Appearance, the chosen
 * Theme and the Custom Themes on their own. Provided Themes offer Duplicate,
 * Custom ones also Edit and Delete; editing replaces the cards by the editor.
 */
export class ThemeCards {
  readonly element: HTMLFieldSetElement;
  private readonly grid = make("div", "theme-cards");
  private editor: ThemeEditor | null = null;

  constructor(
    private readonly appearance: Appearance,
    private readonly themeSetting: ThemeSetting,
  ) {
    this.element = make("fieldset", "settings-group", [make("legend", "", ["Theme"]), this.grid]);
    appearance.subscribe(() => this.show());
    themeSetting.subscribe(() => this.show());
    this.show();
  }

  private get store() {
    return this.themeSetting.store;
  }

  /** Paints the cards in the variant in effect and marks the chosen one. */
  show(): void {
    if (this.editor) return;
    const chosen = this.themeSetting.theme;
    const dark = this.appearance.isDark;
    const custom = new Set(this.store.custom.map((t) => t.id));
    this.grid.replaceChildren(
      ...this.store.all.map((theme) => this.card(theme, theme.id === chosen.id, dark, custom)),
      this.addCard(chosen),
    );
  }

  private card(theme: Theme, checked: boolean, dark: boolean, custom: Set<string>): HTMLElement {
    const input = make("input", "");
    input.type = "radio";
    input.name = "theme";
    input.value = theme.id;
    input.checked = checked;
    input.addEventListener("change", () => (this.themeSetting.theme = theme));
    const label = make("label", "theme-card", [input, theme.name]);
    const variant = dark ? theme.dark : theme.light;
    label.style.background = variant.background;
    label.style.color = variant.text;
    const actions = [button("", "Duplicate", () => this.edit(this.store.draft(theme)))];
    if (custom.has(theme.id)) {
      actions.unshift(button("", "Edit", () => this.edit(theme)));
      actions.push(button("", "Delete", () => this.store.remove(theme.id)));
    }
    return make("div", "theme-item", [label, make("div", "theme-actions", actions)]);
  }

  private addCard(chosen: Theme): HTMLElement {
    const add = button("theme-card theme-add", "+", () => this.edit(this.store.draft(chosen)));
    add.setAttribute("aria-label", "New Theme");
    return add;
  }

  /** Opens the editor on `theme` (a draft or a Custom Theme), applying edits live. */
  private edit(theme: Theme): void {
    const close = () => {
      this.editor = null;
      this.element.querySelector(".theme-editor")?.remove();
      this.grid.hidden = false;
      this.themeSetting.preview(null);
    };
    this.editor = new ThemeEditor(theme, {
      onChange: (draft) => this.themeSetting.preview(draft),
      onCancel: close,
      onDone: (draft) => {
        const saved = this.store.save(draft);
        close();
        this.themeSetting.theme = saved;
      },
    });
    this.grid.hidden = true;
    this.element.append(this.editor.element);
    this.themeSetting.preview(theme);
  }
}

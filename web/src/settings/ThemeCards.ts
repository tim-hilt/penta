import { make } from "../Dom";
import type { Appearance } from "./Appearance";
import { providedThemes } from "./Theme";
import type { ThemeSetting } from "./ThemeSetting";

/**
 * The Theme fieldset of Settings: one Preview card per Theme, Excalidraw first,
 * as a radio group. A card shows the Theme's background with its name in its
 * text colour, in the variant now in effect. Choosing a card applies the Theme
 * at once; the cards follow the Appearance and the chosen Theme on their own.
 */
export class ThemeCards {
  readonly element: HTMLFieldSetElement;
  private readonly cards = providedThemes.map((theme) => {
    const input = make("input", "");
    input.type = "radio";
    input.name = "theme";
    input.value = theme.id;
    input.addEventListener("change", () => (this.themeSetting.theme = theme));
    return { theme, input, label: make("label", "theme-card", [input, theme.name]) };
  });

  constructor(
    private readonly appearance: Appearance,
    private readonly themeSetting: ThemeSetting,
  ) {
    this.element = make("fieldset", "settings-group", [
      make("legend", "", ["Theme"]),
      make(
        "div",
        "theme-cards",
        this.cards.map((card) => card.label),
      ),
    ]);
    appearance.subscribe(() => this.show());
    themeSetting.subscribe(() => this.show());
    this.show();
  }

  /** Paints the cards in the variant in effect and marks the chosen one. */
  show(): void {
    const chosen = this.themeSetting.theme;
    const dark = this.appearance.isDark;
    for (const { theme, input, label } of this.cards) {
      const variant = dark ? theme.dark : theme.light;
      label.style.background = variant.background;
      label.style.color = variant.text;
      input.checked = theme === chosen;
    }
  }
}

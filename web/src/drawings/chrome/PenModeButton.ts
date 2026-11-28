import { type Glyph, glyphSvg } from "./ToolbarModel";

/** Pen-only drawing as the toolbars show it. */
export interface PenMode {
  /** Whether a pen was used (or the user chose): only then is the button there. */
  detected(): boolean;
  on(): boolean;
  set(on: boolean): void;
}

/** Excalidraw's `PenModeIcon`. */
const penGlyph: Glyph = {
  box: 24,
  markup: `<g stroke-width="1.25"><path d="M20 17v-12c0 -1.121 -.879 -2 -2 -2s-2 .879 -2 2v12l2 2l2 -2z"/><path d="M16 7h4"/><path d="M18 19h-13a2 2 0 1 1 0 -4h4a2 2 0 1 0 0 -4h-3"/></g>`,
};

const label = "Pen-only drawing";

/**
 * The toolbars' Pen-only drawing toggle, before the Tool lock, as
 * excalidraw.com's `PenModeButton`: there once a pen was used, since the mode
 * then turns on by itself and fingers stop drawing.
 */
export class PenModeButton {
  readonly element = document.createElement("button");

  constructor(
    private readonly mode: PenMode,
    size: number,
    onChange: () => void,
  ) {
    this.element.type = "button";
    this.element.title = label;
    this.element.setAttribute("aria-label", label);
    this.element.innerHTML = glyphSvg(penGlyph, size);
    this.element.addEventListener("click", () => {
      mode.set(!mode.on());
      onChange();
    });
    this.update();
  }

  update(): void {
    const on = this.mode.on();
    this.element.hidden = !this.mode.detected();
    this.element.setAttribute("aria-pressed", String(on));
    this.element.classList.toggle("checked", on);
  }
}

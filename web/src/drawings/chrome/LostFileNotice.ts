/** How long the notice stays, milliseconds. */
const shownFor = 8000;

/** A short notice that a Disk File is gone and the Drawing no longer saved to it; it goes by itself or on a click. */
export class LostFileNotice {
  readonly element = document.createElement("div");
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    this.element.className = "drawing-notice";
    this.element.setAttribute("role", "status");
    this.element.hidden = true;
    this.element.addEventListener("click", () => this.hide());
  }

  /** Shows the notice for the lost `file`; nothing happens if there is none. */
  update(file: string | undefined): void {
    if (file === undefined) return;
    this.element.textContent = `“${file}” was not found. The Drawing is no longer saved to a file.`;
    this.element.hidden = false;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => this.hide(), shownFor);
  }

  dispose(): void {
    clearTimeout(this.timer);
  }

  private hide(): void {
    this.element.hidden = true;
  }
}

import { make } from "../Dom";

/** How long a confirmation stays, in ms. */
const SHOWN_FOR = 2000;

/** A short message at the bottom of the window that says something was done, then goes. A status for screen readers. */
export class Confirmation {
  private readonly element = make("div", "confirmation");
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    this.element.setAttribute("role", "status");
    this.element.hidden = true;
    document.body.append(this.element);
  }

  show(message: string): void {
    clearTimeout(this.timer);
    this.element.textContent = message;
    this.element.hidden = false;
    this.timer = setTimeout(() => (this.element.hidden = true), SHOWN_FOR);
  }
}

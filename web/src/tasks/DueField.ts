import { button, make } from "../Dom";
import { composeDue, dueFields } from "./Due";

/** The hour a Due time starts at when the Time toggle is switched on, the hour a date alone notifies. */
const defaultTime = "09:00";

/**
 * A Task's Due date in its sheet: a native date input, a Time toggle with a native time input,
 * and a button that clears both. The time can't exist without the date. `changed` gets the new
 * Due date (`undefined` for none), as `ListedTask.due` has it; it is not called for `set`.
 */
export class DueField {
  readonly element = make("fieldset", "tasks-due");
  private readonly date = make("input", "tasks-input");
  private readonly timeToggle = make("input", "");
  private readonly time = make("input", "tasks-input");
  private readonly clear = button("tasks-back", "Clear", () => this.update({ date: "", time: "" }));
  private readonly timeRow: HTMLElement;

  constructor(
    due: string | undefined,
    private readonly changed: (due: string | undefined) => void,
  ) {
    this.date.type = "date";
    this.date.setAttribute("aria-label", "Due date");
    this.time.type = "time";
    this.time.setAttribute("aria-label", "Due time");
    this.timeToggle.type = "checkbox";
    this.clear.setAttribute("aria-label", "Clear Due date");
    this.timeRow = make("div", "tasks-due-row", [
      make("label", "", [this.timeToggle, make("span", "", ["Time"])]),
      this.time,
    ]);
    this.element.append(
      make("legend", "", ["Due"]),
      make("div", "tasks-due-row", [this.date, this.clear]),
      this.timeRow,
    );
    this.date.addEventListener("change", () => this.update(this.fields()));
    this.time.addEventListener("change", () => this.update(this.fields()));
    this.timeToggle.addEventListener("change", () =>
      this.update({ ...this.fields(), time: this.timeToggle.checked ? defaultTime : "" }),
    );
    this.set(due);
  }

  /** Shows exactly `due`, e.g. after Quick Add set one. */
  set(due: string | undefined): void {
    const { date, time } = dueFields(due);
    this.date.value = date;
    this.time.value = time;
    this.timeToggle.checked = time !== "";
    this.timeRow.hidden = this.clear.hidden = date === "";
    this.time.hidden = time === "";
  }

  private fields() {
    return {
      date: this.date.value,
      // A time input emptied by hand is a date alone again.
      time: this.timeToggle.checked ? this.time.value : "",
    };
  }

  private update(fields: { date: string; time: string }): void {
    const due = composeDue(fields);
    this.set(due);
    this.changed(due);
  }
}

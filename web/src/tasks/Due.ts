/**
 * A Task's Due date as the sheet and the rows show it. A Due date is `2025-06-03` or, with a Due
 * time, `2025-06-03T14:00+02:00`; the time shows in the browser's current zone.
 */

/** The date and time inputs' values: `date` as `2025-06-03`, `time` as `14:00`; each empty if none. */
export interface DueFields {
  date: string;
  time: string;
}

const two = (n: number) => String(n).padStart(2, "0");

/** A date alone is its day, at midnight in the current zone; a time is the instant it names. */
function moment(due: string): Date {
  if (due.length > 10) return new Date(due);
  const [year, month, day] = due.split("-").map(Number);
  return new Date(year, month - 1, day);
}

/** `due` as the inputs show it, in the current zone. */
export function dueFields(due: string | undefined): DueFields {
  if (!due) return { date: "", time: "" };
  if (due.length <= 10) return { date: due, time: "" };
  const at = moment(due);
  return {
    date: `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`,
    time: `${two(at.getHours())}:${two(at.getMinutes())}`,
  };
}

/**
 * The Due date the inputs hold: none without a date, as the time can't exist alone. A time takes
 * the UTC offset the current zone has on its day.
 */
export function composeDue({ date, time }: DueFields): string | undefined {
  if (!date) return undefined;
  if (!time) return date;
  const [year, month, day] = date.split("-").map(Number);
  const [hour, minute] = time.split(":").map(Number);
  const offset = -new Date(year, month - 1, day, hour, minute).getTimezoneOffset();
  const sign = offset < 0 ? "-" : "+";
  const magnitude = Math.abs(offset);
  return `${date}T${time}${sign}${two(Math.floor(magnitude / 60))}:${two(magnitude % 60)}`;
}

export type Urgency = "overdue" | "today" | "later";

/** How a Due date reads in a row; `urgency` colours it. */
export interface DueLabel {
  /** `Today`, `Tomorrow`, a weekday within the week, otherwise `3 Jun`, plus the time if any. */
  text: string;
  /** For screen readers, with the urgency in words: "Due tomorrow, 14:00, overdue". */
  spoken: string;
  urgency: Urgency;
}

/** Calendar days from `from`'s day to `to`'s, in the current zone. */
function daysBetween(from: Date, to: Date): number {
  const day = (d: Date) => Date.UTC(d.getFullYear(), d.getMonth(), d.getDate());
  return Math.round((day(to) - day(from)) / 86_400_000);
}

/** A Due time already past counts as overdue, a date alone only once its day is. */
export function dueLabel(due: string, now: Date): DueLabel {
  const at = moment(due);
  const days = daysBetween(now, at);
  const hasTime = due.length > 10;
  const day =
    days === 0
      ? "Today"
      : days === 1
        ? "Tomorrow"
        : days >= 2 && days <= 6
          ? at.toLocaleDateString(undefined, { weekday: "long" })
          : at.toLocaleDateString(undefined, { day: "numeric", month: "short" });
  const time = hasTime ? dueFields(due).time : undefined;
  const urgency: Urgency =
    days < 0 || (hasTime && at < now) ? "overdue" : days === 0 ? "today" : "later";
  // "Today" and "Tomorrow" read mid-sentence in lowercase; dates and weekdays stay as they are.
  const spokenDay = days === 0 || days === 1 ? day.toLowerCase() : day;
  return {
    text: [day, time].filter(Boolean).join(" "),
    spoken: [`Due ${spokenDay}`, time, urgency === "overdue" ? "overdue" : undefined]
      .filter(Boolean)
      .join(", "),
    urgency,
  };
}

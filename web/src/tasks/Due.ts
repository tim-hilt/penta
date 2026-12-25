import { DayName, Urgency, coreDueLabel } from "../core/Core";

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

/** How a Due date reads in a row; `urgency` colours it. */
export interface DueLabel {
  /** `Today`, `Tomorrow`, a weekday within the week, otherwise `3 Jun`, plus the time if any. */
  text: string;
  /** For screen readers, with the urgency in words: "Due tomorrow, 14:00, overdue". */
  spoken: string;
  urgency: "overdue" | "today" | "later";
}

// Made once: a list has a row for each Task, and making a formatter is slow. They format the
// core's day, which is no instant, so the zone is UTC's.
const weekday = new Intl.DateTimeFormat(undefined, { weekday: "long", timeZone: "UTC" });
const dayAndMonth = new Intl.DateTimeFormat(undefined, {
  day: "numeric",
  month: "short",
  timeZone: "UTC",
});

const urgencies = {
  [Urgency.Overdue]: "overdue",
  [Urgency.Today]: "today",
  [Urgency.Later]: "later",
} as const;

/** `due`, a valid Due date, as a row shows it at `now`: the core says which day it is and how pressing, this words it. */
export function dueLabel(due: string, now: Date): DueLabel {
  const offset = (at: Date) => -at.getTimezoneOffset();
  const label = coreDueLabel(due, now.getTime() / 1000, offset(now), offset(moment(due)))!;
  const { name, time } = label;
  const urgency = urgencies[label.urgency];
  const day = new Date(label.day * 86_400_000);
  label.free();
  const named = name === DayName.Today ? "Today" : name === DayName.Tomorrow ? "Tomorrow" : "";
  const date = named || (name === DayName.Weekday ? weekday : dayAndMonth).format(day);
  // "Today" and "Tomorrow" read mid-sentence in lowercase; dates and weekdays stay as they are.
  const spokenDate = named ? named.toLowerCase() : date;
  return {
    text: [date, time].filter(Boolean).join(" "),
    spoken: [`Due ${spokenDate}`, time, urgency === "overdue" ? "overdue" : undefined]
      .filter(Boolean)
      .join(", "),
    urgency,
  };
}

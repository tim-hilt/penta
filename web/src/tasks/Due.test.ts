import { readFileSync } from "node:fs";
import { afterEach, beforeAll, beforeEach, describe, expect, it } from "vitest";
import { loadCore } from "../core/Core";
import { composeDue, dueFields, dueLabel } from "./Due";

const generated = new URL("../../generated/", import.meta.url);
beforeAll(async () => {
  await loadCore(readFileSync(new URL("penta_web_bg.wasm", generated)));
});

let zone: string | undefined;
beforeEach(() => {
  zone = process.env.TZ;
  process.env.TZ = "Europe/Berlin";
});
afterEach(() => {
  if (zone === undefined) delete process.env.TZ;
  else process.env.TZ = zone;
});

describe("the Due date inputs", () => {
  it("splits a date alone and a Due time into the current zone", () => {
    expect(dueFields(undefined)).toEqual({ date: "", time: "" });
    expect(dueFields("2025-06-03")).toEqual({ date: "2025-06-03", time: "" });
    expect(dueFields("2025-06-03T14:00+02:00")).toEqual({ date: "2025-06-03", time: "14:00" });
    // 14:00 in Berlin is 08:00 in New York.
    expect(dueFields("2025-06-03T08:00-04:00")).toEqual({ date: "2025-06-03", time: "14:00" });
    expect(dueFields("2025-06-03T23:30-04:00")).toEqual({ date: "2025-06-04", time: "05:30" });
  });

  it("composes no Due date without a date, so a time can't exist alone", () => {
    expect(composeDue({ date: "", time: "14:00" })).toBeUndefined();
    expect(composeDue({ date: "2025-06-03", time: "" })).toBe("2025-06-03");
  });

  it("gives a time the offset its zone has on its day", () => {
    expect(composeDue({ date: "2025-01-15", time: "14:00" })).toBe("2025-01-15T14:00+01:00");
    expect(composeDue({ date: "2025-06-03", time: "14:00" })).toBe("2025-06-03T14:00+02:00");
  });
});

describe("a Due date in a row", () => {
  const now = new Date("2025-06-03T10:00:00+02:00"); // a Tuesday

  it("reads Today, Tomorrow, a weekday within the week, then the date", () => {
    const text = (due: string) => dueLabel(due, now).text;
    expect(text("2025-06-03")).toBe("Today");
    expect(text("2025-06-04")).toBe("Tomorrow");
    expect(text("2025-06-05")).toBe("Thursday");
    expect(text("2025-06-09")).toBe("Monday");
    // The date follows the locale: 10 Jun or Jun 10.
    expect(text("2025-06-10")).toMatch(/^(10 Jun|Jun 10)$/);
    expect(text("2025-06-04T14:00+02:00")).toBe("Tomorrow 14:00");
  });

  it("colours overdue red, today green and later violet", () => {
    const urgency = (due: string) => dueLabel(due, now).urgency;
    expect(urgency("2025-06-02")).toBe("overdue");
    expect(urgency("2025-06-03")).toBe("today");
    expect(urgency("2025-06-04")).toBe("later");
  });

  it("counts a Due time already past as overdue, a date alone only after its day", () => {
    expect(dueLabel("2025-06-03T09:00+02:00", now).urgency).toBe("overdue");
    expect(dueLabel("2025-06-03T11:00+02:00", now).urgency).toBe("today");
  });

  it("reads the time in the current zone", () => {
    expect(dueLabel("2025-06-04T08:00-04:00", now).text).toBe("Tomorrow 14:00");
  });

  it("speaks its meaning", () => {
    expect(dueLabel("2025-06-04T14:00+02:00", now).spoken).toBe("Due tomorrow, 14:00");
    expect(dueLabel("2025-06-02", now).spoken).toMatch(/^Due (2 Jun|Jun 2), overdue$/);
    expect(dueLabel("2025-06-03", now).spoken).toBe("Due today");
  });
});

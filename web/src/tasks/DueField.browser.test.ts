import { userEvent } from "vitest/browser";
import { describe, expect, it } from "vitest";
import { DueField } from "./DueField";

function open(due?: string) {
  const changes: (string | undefined)[] = [];
  const field = new DueField(due, (picked) => changes.push(picked));
  document.body.append(field.element);
  const q = <T extends HTMLElement>(selector: string) => field.element.querySelector<T>(selector)!;
  return { field, changes, q };
}

describe("the Due field of the Task sheet", () => {
  it("sets a date, adds a time with the toggle, and clears both", async () => {
    const { field, changes, q } = open();
    const date = () => q<HTMLInputElement>('input[type="date"]');
    expect(q<HTMLElement>("button").hidden).toBe(true);

    await userEvent.fill(date(), "2030-05-06");
    expect(changes.at(-1)).toBe("2030-05-06");

    await userEvent.click(q('input[type="checkbox"]'));
    expect(changes.at(-1)).toMatch(/^2030-05-06T09:00[+-]\d\d:\d\d$/);

    await userEvent.fill(q('input[type="time"]'), "14:30");
    expect(changes.at(-1)).toMatch(/^2030-05-06T14:30[+-]\d\d:\d\d$/);

    await userEvent.click(q("button"));
    expect(changes.at(-1)).toBeUndefined();
    expect(date().value).toBe("");
    expect(q<HTMLElement>("button").hidden).toBe(true);
    field.element.remove();
  });

  it("shows a saved Due date and time, and follows set", () => {
    const { field, q } = open("2030-05-06");
    expect(q<HTMLInputElement>('input[type="date"]').value).toBe("2030-05-06");
    expect(q<HTMLInputElement>('input[type="checkbox"]').checked).toBe(false);
    field.set("2030-05-07T08:15+00:00");
    expect(q<HTMLInputElement>('input[type="checkbox"]').checked).toBe(true);
    field.set(undefined);
    expect(q<HTMLInputElement>('input[type="date"]').value).toBe("");
    field.element.remove();
  });
});

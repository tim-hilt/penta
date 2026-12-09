import { userEvent } from "vitest/browser";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { loadCore } from "../core/Core";
import wasmUrl from "../../generated/penta_web_bg.wasm?url";
import { browserHistory } from "../navigation/browserHistory";
import { Navigation } from "../navigation/Navigation";
import { MemoryStorage } from "../storage/MemoryStorage";
import { TaskFiles } from "./TaskFiles";
import { TasksModel } from "./TasksModel";
import { TasksView } from "./TasksView";

beforeAll(async () => {
  await loadCore(fetch(wasmUrl));
});

describe("the Tasks Context's Filters list", () => {
  it("is home: a Filter opens over it, and its '‹ Filters' link and the browser's back return", async () => {
    history.replaceState(null, "", "/tasks");
    const navigation = new Navigation(browserHistory(window), localStorage);
    const model = new TasksModel(await TaskFiles.open(new MemoryStorage()));
    model.addFilter("Work", "@work");
    model.list = { kind: "filters" };
    const noPlaces = { open: () => {}, back: () => {}, close: () => {} };
    const view = new TasksView(model, noPlaces);
    document.body.append(view.element);
    // As App wires them.
    const shown = model.onChange;
    model.onChange = () => {
      shown();
      navigation.showList(model.list);
    };
    navigation.onChange = () => {
      if (navigation.list) model.list = navigation.list;
    };
    navigation.settleList(model.list);
    const heading = () => view.element.querySelector(".tasks-filter-title")?.textContent;
    const back = () => view.element.querySelector<HTMLButtonElement>(".tasks-back");

    expect(location.pathname).toBe("/tasks/filters");
    expect(view.element.querySelector(".tasks-switch")).toBeNull();
    expect(back()).toBeNull();

    await userEvent.click(view.element.querySelector(".task-open")!);
    expect(location.pathname).toBe(`/tasks/filter/${model.filters[0].id}`);
    expect(heading()).toBe("Work");

    await userEvent.click(back()!);
    expect(location.pathname).toBe("/tasks/filters");
    expect(model.list).toEqual({ kind: "filters" });
    expect(back()).toBeNull();

    window.history.back();
    await vi.waitFor(() => expect(heading()).toBe("Work"));
    view.element.remove();
  });
});

describe("the Tasks Context's toast", () => {
  it("takes Closed rows away at once and Reverts them all together", async () => {
    const model = new TasksModel(await TaskFiles.open(new MemoryStorage()));
    model.addFilter("Work", "@work");
    model.list = { kind: "filter", id: model.filters[0].id };
    for (const title of ["a", "b", "c"]) model.add(title, { tags: ["work"] });
    const view = new TasksView(model, { open: () => {}, back: () => {}, close: () => {} });
    document.body.append(view.element);
    const rows = () => [...view.element.querySelectorAll(".task-title")].map((t) => t.textContent);
    const circle = () => view.element.querySelector<HTMLButtonElement>(".task-circle")!;
    const toast = () => view.element.querySelector<HTMLElement>(".tasks-toast")!;

    await userEvent.click(circle());
    await vi.waitFor(() => expect(rows()).toEqual(["b", "c"]));
    expect(toast().textContent).toContain("a done");
    await userEvent.click(circle());
    await vi.waitFor(() => expect(rows()).toEqual(["c"]));
    expect(toast().textContent).toContain("2 Tasks closed");

    await userEvent.click(toast().querySelector("button")!);
    await vi.waitFor(() => expect(rows()).toEqual(["a", "b", "c"]));
    expect(toast().hidden).toBe(true);
    view.element.remove();
  });
});

describe("a Task row's Due date", () => {
  it("shows for a Task without Tags, in its urgency colour, with its meaning", async () => {
    const model = new TasksModel(await TaskFiles.open(new MemoryStorage()));
    model.addFilter("All", "*");
    model.list = { kind: "filter", id: model.filters[0].id };
    model.add("Pay rent", { due: "2020-01-01" });
    const view = new TasksView(model, { open: () => {}, back: () => {}, close: () => {} });
    document.body.append(view.element);
    const due = view.element.querySelector<HTMLElement>(".task-meta > .task-due")!;
    expect(due.classList.contains("due-overdue")).toBe(true);
    expect(due.getAttribute("aria-label")).toMatch(/^Due .*, overdue$/);
    view.element.remove();
  });
});

import { userEvent } from "vitest/browser";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { loadCore } from "../core/Core";
import wasmUrl from "../../generated/pkm_web_bg.wasm?url";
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

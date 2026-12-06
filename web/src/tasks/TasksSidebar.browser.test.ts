import { userEvent } from "vitest/browser";
import { beforeAll, describe, expect, it } from "vitest";
import { loadCore } from "../core/Core";
import wasmUrl from "../../generated/penta_web_bg.wasm?url";
import { browserHistory } from "../navigation/browserHistory";
import { Navigation } from "../navigation/Navigation";
import { MemoryStorage } from "../storage/MemoryStorage";
import { TaskFiles } from "./TaskFiles";
import { TasksModel } from "./TasksModel";
import { TasksSidebar } from "./TasksSidebar";

beforeAll(async () => {
  await loadCore(fetch(wasmUrl));
});

async function sidebar() {
  history.replaceState(null, "", "/tasks");
  const navigation = new Navigation(browserHistory(window), localStorage);
  const model = new TasksModel(await TaskFiles.open(new MemoryStorage()));
  const element = document.createElement("div");
  document.body.append(element);
  const view = new TasksSidebar(model, navigation, element);
  model.onChange = () => view.update();
  // As in App: the address names the list shown.
  navigation.onChange = () => {
    if (navigation.list) model.list = navigation.list;
    view.update();
  };
  const rows = () => [...element.querySelectorAll(".tasks-sidebar-row")].map((r) => r.textContent);
  return { model, element, view, rows, navigation };
}

describe("the Tasks section of the sidebar", () => {
  it("lists the Filters with their counts (none at 0), and folds", async () => {
    const { model, element, rows } = await sidebar();
    model.add("A", { tags: ["work"] });
    model.addFilter("Work", "@work");
    model.addFilter("None", "@nothing");
    expect(rows()).toEqual(["Filters", "Work1", "None"]);

    const fold = element.querySelector<HTMLButtonElement>(".tasks-sidebar-fold")!;
    expect(fold.getAttribute("aria-expanded")).toBe("true");
    await userEvent.click(fold);
    expect(element.querySelector<HTMLElement>(".tasks-sidebar-rows")!.hidden).toBe(true);
    expect(fold.getAttribute("aria-expanded")).toBe("false");
    await userEvent.click(fold);
    expect(element.querySelector<HTMLElement>(".tasks-sidebar-rows")!.hidden).toBe(false);
    element.remove();
  });

  it("selects a row's list, and New Filter from the '+' selects the new Filter", async () => {
    const { model, element, navigation } = await sidebar();
    navigation.select("notes");
    await userEvent.click(element.querySelector(".tasks-sidebar-new")!);
    expect(navigation.selected).toBe("tasks");
    await userEvent.type(document.querySelector<HTMLInputElement>("[aria-label=Title]")!, "Home");
    await userEvent.type(document.querySelector<HTMLInputElement>("[aria-label=Query]")!, "@home");
    await userEvent.click(document.querySelector<HTMLButtonElement>(".tasks-confirm")!);
    expect(model.list).toEqual({ kind: "filter", id: model.filters[0].id });
    expect(element.querySelector("[aria-current]")?.textContent).toBe("Home");

    navigation.select("notes");
    const entries = history.length;
    await userEvent.click(element.querySelector(".tasks-sidebar-row")!);
    expect(navigation.selected).toBe("tasks");
    expect(history.length).toBe(entries + 1);
    expect(model.list).toEqual({ kind: "filters" });
    expect(element.querySelector("[aria-current]")?.textContent).toBe("Filters");
    element.remove();
  });
});

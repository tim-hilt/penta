import { make } from "../Dom";
import { RowDrag } from "./RowDrag";
import { deleteFilterDialog, filterDialog } from "./FilterDialogs";
import type { RowMenu, RowMenuItem } from "./RowMenu";
import type { Filter, TasksModel } from "./TasksModel";

/**
 * The menu of a Filter's row, in the Filters list and the sidebar: New Filter…
 * (through `create`, which the place shows the dialog by), Edit and Delete,
 * whose dialogs are shown in `host`.
 */
export function filterMenuItems(
  model: TasksModel,
  host: HTMLElement,
  filter: Filter,
  create: () => void,
): RowMenuItem[] {
  return [
    { label: "New Filter…", run: create },
    { label: "Edit", run: () => filterDialog(model, host, filter) },
    { label: "Delete", run: () => deleteFilterDialog(model, host, filter), danger: true },
  ];
}

/**
 * The rows of the Filters list: each Filter with its Title, its Query (or why
 * it can't be read) and how many Open Tasks it matches. A row opens the
 * Filter; its menu (right click, long press) is `menuItems`; rows are
 * dragged to reorder, by the `drag` of the view.
 */
export function filterRows(
  filters: readonly Filter[],
  openFilter: (filter: Filter) => void,
  menuItems: (filter: Filter) => RowMenuItem[],
  menu: RowMenu,
  drag: RowDrag<Filter>,
): HTMLElement[] {
  return filters.map((filter) => {
    const title = make("span", "task-title", [filter.title]);
    if (filter.favorite) {
      const star = make("span", "filter-star", ["★"]);
      star.setAttribute("role", "img");
      star.setAttribute("aria-label", "Favorite");
      title.append(" ", star);
    }
    const text = make("span", "task-text", [title]);
    const detail = make("span", "task-description filter-query", [filter.error ?? filter.query]);
    detail.classList.toggle("error", filter.error !== undefined);
    text.append(detail);
    const open = make("button", "task-open", [text]);
    open.type = "button";
    open.setAttribute("aria-haspopup", "menu");
    open.addEventListener("click", () => openFilter(filter));
    const line = make("div", "task-line", [open]);
    if (filter.error === undefined) {
      const count = make("span", "filter-count", [String(filter.matches)]);
      count.setAttribute("aria-label", `${filter.matches} Open Tasks`);
      line.append(count);
    }
    const row = make("li", "task-row", [line]);
    menu.attach(row, () => menuItems(filter), open);
    drag.attachRow(row, filter);
    return row;
  });
}

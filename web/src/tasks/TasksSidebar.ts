import { button, make } from "../Dom";
import type { Navigation } from "../navigation/Navigation";
import { filterDialog } from "./FilterDialogs";
import { filterMenuItems } from "./FiltersList";
import { RowMenu } from "./RowMenu";
import type { TasksList, TasksModel } from "./TasksModel";

const glyph = (path: string) =>
  `<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${path}</svg>`;

/**
 * The Tasks section of the Contexts sidebar, as the native app has it: a
 * "Filters" row, then every Filter in order with how many Open Tasks it
 * matches (none at 0). Rows select Tasks and show their list; a Filter's
 * menu (right click, long press) is the Filters list's. Beside the Tasks link
 * are a "+" (New Filter; shown on hover, or while Tasks is selected) and a
 * toggle that folds the rows, unfolded at every load. Call `update` after the
 * model or the `Navigation` changed.
 */
export class TasksSidebar {
  private readonly rows = make("ul", "tasks-sidebar-rows");
  private readonly fold = button("tasks-sidebar-fold", "", () => {
    this.folded = !this.folded;
    this.update();
  });
  private readonly menu: RowMenu;
  private folded = false;

  /** `element` is the section's place in the sidebar (`Shell.section`). */
  constructor(
    private readonly model: TasksModel,
    private readonly navigation: Navigation,
    private readonly element: HTMLElement,
  ) {
    const add = button("tasks-sidebar-new", "", () => this.newFilter());
    add.innerHTML = glyph('<path d="M12 5v14M5 12h14"/>');
    add.title = add.ariaLabel = "New Filter";
    this.fold.title = "Filters";
    this.menu = new RowMenu(element);
    this.element.append(
      make("div", "tasks-sidebar-actions", [add, this.fold]),
      this.rows,
      this.menu.element,
    );
    this.update();
  }

  /** Shows the Filters, which of them is selected, and whether they are folded. */
  update(): void {
    const { model } = this;
    this.menu.hide();
    this.fold.innerHTML = glyph(
      this.folded ? '<path d="M9 6l6 6-6 6"/>' : '<path d="M6 9l6 6 6-6"/>',
    );
    this.fold.setAttribute("aria-expanded", String(!this.folded));
    this.fold.setAttribute("aria-label", this.folded ? "Show Filters" : "Hide Filters");
    this.rows.hidden = this.folded;
    const { selected, settings } = this.navigation;
    const shown = selected === "tasks" && settings === undefined ? model.list : undefined;
    const row = (title: string, list: TasksList, count?: number) => {
      const open = button("tasks-sidebar-row", "", () => this.show(list));
      open.append(make("span", "tasks-sidebar-title", [title]));
      if (count) open.append(make("span", "tasks-sidebar-count", [String(count)]));
      const current =
        list.kind === "filters"
          ? shown?.kind === "filters"
          : shown?.kind === "filter" && shown.id === list.id;
      if (current) open.setAttribute("aria-current", "page");
      return make("li", "", [open]);
    };
    this.rows.replaceChildren(
      row("Filters", { kind: "filters" }),
      ...model.filters.map((filter) => {
        const item = row(filter.title, { kind: "filter", id: filter.id }, filter.matches);
        const open = item.firstElementChild as HTMLElement;
        this.menu.attach(
          item,
          () => filterMenuItems(model, this.element, filter, () => this.newFilter()),
          open,
        );
        return item;
      }),
    );
  }

  /** Selects Tasks, and in it `list`. */
  private show(list: TasksList): void {
    this.navigation.select("tasks");
    this.model.list = list;
  }

  /** Selects Tasks, as the saved Filter is shown there, and asks for the Filter. */
  private newFilter(): void {
    this.navigation.select("tasks");
    filterDialog(this.model, this.element);
  }
}

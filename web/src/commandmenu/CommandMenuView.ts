import { make } from "../Dom";
import { contextIcon } from "../shell/Shell";
import { tagLabel } from "../tasks/TagLabel";
import type { CommandMenuModel, ItemContext, ItemRow } from "./CommandMenuModel";

/** What a row is called to a screen reader. */
const kinds: Record<ItemContext, string> = {
  tasks: "Task",
  notes: "Note",
  drawings: "Drawing",
  bookmarks: "Bookmark",
};

/** `snippet` as nodes, with the match in a `<mark>`. */
function snippetNodes(row: ItemRow): (Node | string)[] {
  const { snippet, matchStart, matchEnd } = row;
  if (matchStart >= matchEnd) return [snippet];
  return [
    snippet.slice(0, matchStart),
    make("mark", "", [snippet.slice(matchStart, matchEnd)]),
    snippet.slice(matchEnd),
  ];
}

/**
 * The Command Menu as a floating panel over a dimmed window: a native modal
 * `<dialog>` (focus stays inside, Escape closes), with a combobox field and a
 * listbox of rows. ⌘K (Ctrl-K elsewhere) toggles it from anywhere.
 */
export class CommandMenuView {
  private readonly dialog = make("dialog", "command-menu");
  private readonly field = make("input", "command-menu-field");
  private readonly list = make("ul", "command-menu-list");
  private readonly status = make("div", "command-menu-status");
  /** The row count last announced. */
  private announced = -1;

  constructor(
    private readonly model: CommandMenuModel,
    /** Colours of the Tags by name; `undefined` is Default. */
    private readonly tagColors: () => Map<string, string | undefined>,
    isMac = /Mac|iPhone|iPad/.test(navigator.platform),
  ) {
    const { dialog, field, list, status } = this;
    field.type = "text";
    field.placeholder = "Search…";
    field.autocomplete = "off";
    field.spellcheck = false;
    field.setAttribute("role", "combobox");
    field.setAttribute("aria-label", "Search");
    field.setAttribute("aria-expanded", "true");
    field.setAttribute("aria-controls", "command-menu-list");
    field.setAttribute("aria-autocomplete", "list");
    list.id = "command-menu-list";
    list.setAttribute("role", "listbox");
    list.setAttribute("aria-label", "Results");
    status.setAttribute("role", "status");
    dialog.setAttribute("aria-label", "Command Menu");
    dialog.append(field, list, status);
    document.body.append(dialog);

    field.addEventListener("input", () => model.type(field.value));
    field.addEventListener("keydown", (event) => {
      if (event.isComposing) return;
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        model.move(event.key === "ArrowDown" ? 1 : -1);
      } else if (event.key === "Enter") {
        event.preventDefault();
        model.run();
      }
    });
    // A click on the dimmed window, outside the panel, closes it.
    dialog.addEventListener("click", (event) => {
      if (event.target === dialog) model.close();
    });
    // Escape closes the dialog itself; the model follows.
    dialog.addEventListener("close", () => model.close());
    list.addEventListener("click", (event) => {
      const row = (event.target as Element).closest<HTMLElement>("[data-index]");
      if (row) model.run(Number(row.dataset.index));
    });
    document.addEventListener("keydown", (event) => {
      const modifier = isMac ? event.metaKey : event.ctrlKey;
      if (event.key.toLowerCase() !== "k" || !modifier || event.altKey || event.shiftKey) return;
      event.preventDefault();
      model.toggle();
    });
    model.onChange = () => this.update();
  }

  private update(): void {
    const { model, dialog, field } = this;
    if (!model.isOpen) {
      this.announced = -1;
      if (dialog.open) dialog.close();
      return;
    }
    if (!dialog.open) {
      field.value = "";
      dialog.showModal();
      field.focus();
    }
    const colors = this.tagColors();
    this.list.replaceChildren(
      ...model.rows.map((row, index) => {
        const item = make("li", "command-menu-row", [
          make("span", "command-menu-icon"),
          this.text(row, colors),
        ]);
        item.firstElementChild!.innerHTML = contextIcon(row.context);
        item.id = `command-menu-row-${index}`;
        item.dataset.index = String(index);
        item.setAttribute("role", "option");
        item.setAttribute("aria-selected", String(index === model.selected));
        item.setAttribute("aria-label", `${kinds[row.context]}, ${row.title || row.snippet}`);
        return item;
      }),
    );
    const active = this.list.children[model.selected];
    if (active) {
      this.field.setAttribute("aria-activedescendant", active.id);
      active.scrollIntoView({ block: "nearest" });
    } else {
      this.field.removeAttribute("aria-activedescendant");
    }
    this.announce();
  }

  private text(row: ItemRow, colors: Map<string, string | undefined>): HTMLElement {
    const title = make("span", "command-menu-title", [row.title || "Untitled"]);
    if (row.priority !== undefined)
      title.prepend(
        make("span", `command-menu-priority priority-${row.priority}`, [`P${row.priority} `]),
      );
    const lines: HTMLElement[] = [title];
    if (row.snippet !== "") lines.push(make("span", "command-menu-snippet", snippetNodes(row)));
    if (row.tags.length > 0) {
      const labels = row.tags.flatMap((tag) => [tagLabel(tag, colors.get(tag)), " "]).slice(0, -1);
      lines.push(make("span", "command-menu-tags", labels));
    }
    return make("span", "command-menu-text", lines);
  }

  /** Says how many rows there are when the number changed. */
  private announce(): void {
    const count = this.model.rows.length;
    if (count === this.announced) return;
    this.announced = count;
    this.status.textContent =
      this.model.query.trim() === "" ? "" : count === 0 ? "No results" : `${count} results`;
  }
}

import { make } from "../Dom";
import { contextIcon } from "../shell/Shell";
import { QuickAddField } from "../tasks/QuickAddField";
import { tagLabel } from "../tasks/TagLabel";
import type { TasksModel } from "../tasks/TasksModel";
import type { CommandMenuModel, ItemContext, ItemRow, Row } from "./CommandMenuModel";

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

/** What a Command row shows in place of a Context's symbol. */
const commandIcon =
  '<svg viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M13 3L5 13.5h6L10 21l8-10.5h-6z"/></svg>';

/**
 * The Command Menu as a floating panel over a dimmed window: a native modal
 * `<dialog>` (focus stays inside, Escape closes), with the Quick Add field (its Shortcuts
 * highlighted, Return runs the selected row, ⌘Return adds a Task) and a listbox of rows.
 * ⌘K (Ctrl-K elsewhere) toggles it from anywhere.
 */
export class CommandMenuView {
  private readonly dialog = make("dialog", "command-menu");
  private readonly field: QuickAddField;
  /** The field's text box, which has the focus. */
  private readonly editor: Element;
  private readonly list = make("ul", "command-menu-list");
  private readonly status = make("div", "command-menu-status");
  private readonly tagColors: () => Map<string, string | undefined>;
  /** The row count last announced. */
  private announced = -1;

  constructor(
    private readonly model: CommandMenuModel,
    /** Suggests Tags, and colours them. */
    tasks: TasksModel,
    isMac = /Mac|iPhone|iPad/.test(navigator.platform),
  ) {
    this.tagColors = () => new Map(tasks.allTags.map((t) => [t.name, t.color]));
    const field = new QuickAddField(tasks, model.quickAdd, {
      label: "Search or run…",
      submit: () => model.run(),
    });
    this.field = field;
    const { dialog, list, status } = this;
    list.id = "command-menu-list";
    list.setAttribute("role", "listbox");
    list.setAttribute("aria-label", "Results");
    status.setAttribute("role", "status");
    dialog.setAttribute("aria-label", "Command Menu");
    // The field's own Tag suggestions and the rows are both what it controls.
    const editor = field.element.querySelector(".tasks-quick-input")!;
    editor.setAttribute("aria-controls", `${editor.getAttribute("aria-controls")} ${list.id}`);
    this.editor = editor;
    dialog.append(field.element, list, status);
    document.body.append(dialog);

    // Typing, picks and Ignores reach the field's own handlers first.
    field.element.addEventListener("input", () => model.refresh());
    field.element.addEventListener(
      "keydown",
      (event) => {
        if (event.isComposing) return;
        if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
          event.preventDefault();
          event.stopPropagation();
          model.addTask();
        }
      },
      true,
    );
    field.element.addEventListener("keydown", (event) => {
      if (event.isComposing || event.defaultPrevented) return;
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        model.move(event.key === "ArrowDown" ? 1 : -1);
      }
    });
    // A click on the dimmed window, outside the panel, closes it.
    dialog.addEventListener("click", (event) => {
      if (event.target === dialog) model.close();
    });
    // Escape closes the dialog itself; the model follows.
    dialog.addEventListener("close", () => model.close());
    // Touch previews a Theme or Appearance at the first tap and keeps it at the second.
    let touched = false;
    list.addEventListener("pointerdown", (event) => (touched = event.pointerType === "touch"));
    list.addEventListener("click", (event) => {
      const row = (event.target as Element).closest<HTMLElement>("[data-index]");
      if (!row) return;
      const index = Number(row.dataset.index);
      if (touched) model.tap(index);
      else model.run(index);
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
    const { model, dialog } = this;
    if (!model.isOpen) {
      this.announced = -1;
      if (dialog.open) dialog.close();
      return;
    }
    if (!dialog.open) {
      this.field.clear();
      dialog.showModal();
      this.field.focus();
    }
    const colors = this.tagColors();
    this.list.replaceChildren(
      ...model.rows.map((row, index) => {
        const item = make("li", "command-menu-row", [
          make("span", "command-menu-icon"),
          row.kind === "item"
            ? this.text(row, colors)
            : make("span", "command-menu-text", [
                make("span", "command-menu-title", [row.label, ...(row.current ? [" ✓"] : [])]),
              ]),
        ]);
        item.firstElementChild!.innerHTML =
          row.kind === "item" ? contextIcon(row.context) : commandIcon;
        item.id = `command-menu-row-${index}`;
        item.dataset.index = String(index);
        item.setAttribute("role", "option");
        item.setAttribute("aria-selected", String(index === model.selected));
        item.setAttribute("aria-label", this.name(row));
        return item;
      }),
    );
    // Tag suggestions have the selection of their own while they are open.
    const active = this.list.children[model.selected];
    if (active && !this.field.isSuggesting) {
      this.editor.setAttribute("aria-activedescendant", active.id);
      active.scrollIntoView({ block: "nearest" });
    }
    this.announce();
  }

  /** What a row is called to a screen reader. */
  private name(row: Row): string {
    return row.kind === "item"
      ? `${kinds[row.context]}, ${row.title || row.snippet}`
      : `Command, ${row.label}${row.current ? ", current" : ""}`;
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

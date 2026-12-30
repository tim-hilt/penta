import {
  firstMatch,
  insertAttachment,
  rawRange,
  returnAt,
  shiftItems,
  toggleInline,
} from "../core/Core";
import { button, make } from "../Dom";
import { openWebLink } from "../WebLink";
import type { DescriptionAttachments } from "./DescriptionAttachments";
import { RowMenu, type RowMenuItem } from "./RowMenu";
import { type Raw, descriptionNodes, hangListItems } from "./DescriptionText";
import { formatKey, linkPaste } from "./TitleText";
import {
  caretOffset,
  centreSelection,
  placeCaret,
  selectRange,
  selectionOffsets,
} from "./TextCaret";

/**
 * The Description of a Task, edited in Live Preview: its model is the Markdown
 * string, which is all the element holds. The browser edits the text; after each
 * edit, and when the caret moves to another line, the field is drawn again from
 * the core's parse, with the caret kept. Every line is rendered but the one
 * with the caret (the whole fence, in a code block), which shows its markers.
 * Rendered links open on a click; pasting inserts plain text, but an address
 * pasted over selected text makes it a link (`pasteLink`). A picture pasted
 * or dropped, or chosen with the Attach button (`controls`), is added through
 * `attachments` and put on a line of its own as an Attachment, at the caret or
 * else at the end; one that can't be kept is refused with a short notice.
 * Without `attachments` they are ignored. An Image's menu (right click, long
 * press) copies it to the clipboard.
 */
export class DescriptionField {
  /** The `contenteditable` element, which sends `input` events like a text field. */
  readonly element = make("div", "tasks-input tasks-description");
  /** The Attach button, a file picker's input and the notice of a refusal, for the view to put next to the field; empty without `attachments`. */
  readonly controls = make("div", "tasks-attach");
  private readonly notice = make("span", "tasks-attach-notice");
  /** Text and raw range as last drawn, to draw only what changed. */
  private drawn: string | undefined;
  private composing = false;
  /** The texts and carets to undo and redo through, and where in them the field is. */
  private history: { text: string; caret: number | undefined }[] = [];
  private at = -1;
  /** The menu of an Image, put next to the field when it first opens. */
  private readonly menu = new RowMenu(document.body);

  constructor(
    text = "",
    private readonly attachments?: DescriptionAttachments,
  ) {
    const editor = this.element;
    editor.setAttribute("contenteditable", "plaintext-only");
    editor.setAttribute("role", "textbox");
    editor.setAttribute("aria-multiline", "true");
    editor.setAttribute("aria-label", "Description");
    editor.dataset.placeholder = "Description";
    editor.autocapitalize = "sentences";
    editor.spellcheck = true;
    this.value = text;
    if (attachments) this.buildControls();
    // Measured again once shown, and when the width changes what a lead measures.
    new ResizeObserver(() => hangListItems(editor)).observe(editor);
    editor.addEventListener("input", (event) => {
      if (!(event as InputEvent).isComposing) {
        this.draw();
        this.record();
      }
    });
    editor.addEventListener("compositionstart", () => (this.composing = true));
    editor.addEventListener("compositionend", () => {
      this.composing = false;
      this.draw();
      this.record();
    });
    editor.addEventListener("beforeinput", (event) => this.beforeInput(event));
    editor.addEventListener("keydown", (event) => this.keyDown(event));
    editor.addEventListener("mousedown", openWebLink);
    this.menu.attach(editor, (pressed) => this.imageMenu(pressed));
    editor.addEventListener("paste", (event) => {
      const edit = linkPaste(event, this.value, selectionOffsets(editor));
      if (edit) this.apply(edit);
      else this.take(event, event.clipboardData);
    });
    editor.addEventListener("dragover", (event) => {
      if (this.attachments && hasFiles(event.dataTransfer)) event.preventDefault();
    });
    editor.addEventListener("drop", (event) =>
      this.take(event, event.dataTransfer, offsetAt(event.clientX, event.clientY, this.element)),
    );
    const moved = () => {
      if (!this.composing) this.draw();
    };
    editor.addEventListener("focus", () => document.addEventListener("selectionchange", moved));
    editor.addEventListener("blur", () => {
      document.removeEventListener("selectionchange", moved);
      this.draw();
    });
  }

  /** The Markdown text. */
  get value(): string {
    return this.element.textContent ?? "";
  }

  set value(text: string) {
    this.drawn = undefined;
    this.draw(text);
    this.history = [{ text, caret: undefined }];
    this.at = 0;
  }

  /** Takes the keyboard focus. */
  focus(): void {
    this.element.focus();
  }

  /** Scrolls to the first match of `query` in the text (ignoring case and accents) and selects it, with the focus; does nothing if there is none. */
  reveal(query: string): void {
    const found = firstMatch(this.value, query);
    if (!found) return;
    this.element.focus({ preventScroll: true });
    selectRange(this.element, found.start, found.end);
    centreSelection();
  }

  /** Adds the Images and Videos `data` carries, at `at` (the selection, if none), instead of the browser's own paste or drop; text and anything else is left to it. */
  private take(event: Event, data: DataTransfer | null, at?: number): void {
    const media = [...(data?.files ?? [])].filter(
      (file) => file.type.startsWith("image/") || file.type.startsWith("video/"),
    );
    if (!this.attachments || media.length === 0) return;
    event.preventDefault();
    const selected = at === undefined ? selectionOffsets(this.element) : { start: at, end: at };
    void this.insertFiles(media, selected);
  }

  /** The Attach button: a file picker for several Images and Videos, whose choice goes in where the caret was when it was pressed. */
  private buildControls(): void {
    const picker = make("input", "");
    picker.type = "file";
    picker.multiple = true;
    picker.accept = ATTACHABLE;
    picker.hidden = true;
    let selected: { start: number; end: number } | undefined;
    const attach = button("tasks-attach-button", "Attach", () => {
      selected = selectionOffsets(this.element);
      picker.value = "";
      picker.click();
    });
    // Pressing it must not take the caret from the field.
    attach.addEventListener("mousedown", (event) => event.preventDefault());
    picker.addEventListener("change", () => {
      const files = [...(picker.files ?? [])];
      if (files.length > 0) void this.insertFiles(files, selected);
    });
    this.notice.setAttribute("role", "status");
    this.controls.append(attach, picker, this.notice);
  }

  /** Puts the files, in order, each on a line of its own at `selected` (the end if there is none); the ones that can't be kept are named in the notice. */
  private async insertFiles(files: File[], selected: { start: number; end: number } | undefined) {
    const end = this.value.length;
    let { start, end: stop } = selected ?? { start: end, end };
    const refused: string[] = [];
    this.notice.textContent = "";
    for (const file of files) {
      const reference = await this.attachments?.add(new Uint8Array(await file.arrayBuffer()));
      if (reference === undefined) {
        refused.push(file.name);
        continue;
      }
      const edit = insertAttachment(this.value, start, stop, reference);
      this.apply(edit);
      start = stop = edit.selectionEnd;
    }
    if (refused.length > 0)
      this.notice.textContent = `Not attached: ${refused.join(", ")}. Only images, MP4 and MOV work.`;
  }

  /** Undo and redo walk our history. Return continues or ends a list item, else breaks the line: the browser's own leaves a second break after the last line. */
  private beforeInput(event: InputEvent): void {
    const undo = event.inputType === "historyUndo";
    if (undo || event.inputType === "historyRedo") {
      event.preventDefault();
      this.travel(undo ? -1 : 1);
      return;
    }
    if (event.inputType !== "insertParagraph" && event.inputType !== "insertLineBreak") return;
    event.preventDefault();
    const selected = selectionOffsets(this.element);
    if (selected) this.apply(returnAt(this.value, selected.start, selected.end));
  }

  /** Mod-Z and Mod-Shift-Z undo and redo; Mod-B, Mod-I and Mod-E toggle Inline formatting; Tab and Shift-Tab indent and outdent the list items, and elsewhere move the focus on. */
  private keyDown(event: KeyboardEvent): void {
    if ((event.metaKey || event.ctrlKey) && !event.altKey && event.key.toLowerCase() === "z") {
      event.preventDefault();
      this.travel(event.shiftKey ? 1 : -1);
      return;
    }
    const selected = selectionOffsets(this.element);
    if (!selected) return;
    const format = formatKey(event);
    if (format !== undefined) {
      event.preventDefault();
      this.apply(toggleInline(this.value, selected.start, selected.end, format));
      return;
    }
    if (event.key !== "Tab" || event.altKey || event.ctrlKey || event.metaKey) return;
    const edit = shiftItems(this.value, selected.start, selected.end, event.shiftKey);
    if (!edit) return;
    event.preventDefault();
    this.apply(edit);
  }

  /** Applies a core edit to the text and selects what it says. */
  private apply(edit: ReturnType<typeof returnAt>): void {
    const text = this.value;
    this.draw(
      text.slice(0, edit.start) + edit.replacement + text.slice(edit.end),
      edit.selectionEnd,
    );
    selectRange(this.element, edit.selectionStart, edit.selectionEnd);
    this.element.dispatchEvent(new Event("input", { bubbles: true }));
  }

  /** Remembers the text and caret as a state to undo to. */
  private record(): void {
    const top = this.history[this.at];
    if (top?.text === this.value) return;
    this.history.splice(this.at + 1, Infinity, {
      text: this.value,
      caret: caretOffset(this.element),
    });
    this.at++;
  }

  /** Steps through the history, as the browser's own undo can't follow a field that is drawn again. */
  private travel(step: -1 | 1): void {
    const state = this.history[this.at + step];
    if (!state) return;
    this.at += step;
    this.draw(state.text, state.caret ?? state.text.length);
    this.element.dispatchEvent(new Event("input", { bubbles: true }));
  }

  /** Draws `text` (the element's, unless a change is handed in) again if it or what is raw changed, with the caret kept or put at `moveTo`. */
  private draw(text = this.value, moveTo?: number): void {
    const editing = document.activeElement === this.element;
    const caret = moveTo ?? (editing ? caretOffset(this.element) : undefined);
    // A selected range keeps what is drawn: drawing again would drop it.
    if (editing && caret === undefined && this.drawn !== undefined) return;
    const raw: Raw | undefined = caret === undefined ? undefined : rawRange(text, caret);
    const key = JSON.stringify([text, raw && [raw.start, raw.end]]);
    if (key === this.drawn) return;
    this.drawn = key;
    const nodes = descriptionNodes(text, raw, this.attachments);
    this.element.replaceChildren(...nodes);
    // A last line break shows only with something after it, in the box of an unclosed code block.
    if (text.endsWith("\n")) {
      const last = this.element.lastElementChild;
      const unclosed = last === this.element.lastChild && last?.matches(".md-fence");
      (unclosed ? last! : this.element).append(document.createElement("br"));
    }
    if (this.element.isConnected) hangListItems(this.element);
    if (caret !== undefined) placeCaret(this.element, caret);
  }

  /** The menu of the Image `pressed` is; none for anything else. */
  private imageMenu(pressed: Element): RowMenuItem[] | undefined {
    const reference = pressed.closest<HTMLElement>("img.md-picture")?.dataset.reference;
    const attachments = this.attachments;
    if (reference === undefined || !attachments) return undefined;
    if (!this.menu.element.isConnected) this.element.after(this.menu.element);
    return [
      {
        label: "Copy Image to Clipboard",
        run: () => void attachments.copy(reference),
      },
    ];
  }
}

/** What the file picker offers: Images, MP4 and MOV. */
const ATTACHABLE = "image/*,video/mp4,video/quicktime";

const hasFiles = (data: DataTransfer | null) => data?.types.includes("Files") === true;

/** The text offset of the point `x`, `y` in `root`, where a drop landed; none if it isn't in its text. */
function offsetAt(x: number, y: number, root: HTMLElement): number | undefined {
  const position = document.caretPositionFromPoint?.(x, y);
  if (!position || !root.contains(position.offsetNode)) return undefined;
  const range = document.createRange();
  range.selectNodeContents(root);
  range.setEnd(position.offsetNode, position.offset);
  return range.toString().length;
}

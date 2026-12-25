import { CanvasRenderer } from "./rendering/CanvasRenderer";
import { SceneSync } from "./rendering/SceneSync";
import { cssCursor } from "./rendering/CursorStyle";
import { CanvasInput } from "./input/CanvasInput";
import { ImageInput, pickImages } from "./images/ImageInput";
import { CanvasClipboard } from "./input/CanvasClipboard";
import { FileCommand, fileCommandOf } from "./input/KeyboardShortcuts";
import { ExportDialog } from "./export/ExportDialog";
import { insertImages } from "./images/ImageInsertion";
import { ZoomControls } from "./chrome/ZoomControls";
import { ZoomMenu } from "./chrome/ZoomMenu";
import { Toolbar } from "./chrome/Toolbar";
import { UndoRedoControls } from "./chrome/UndoRedoControls";
import { PropertiesPanel } from "./chrome/PropertiesPanel";
import { PhoneChrome } from "./chrome/PhoneChrome";
import { ContextMenu } from "./chrome/ContextMenu";
import { type MenuEntry, openContextMenu } from "./chrome/ContextMenuModel";
import { MainMenu } from "./chrome/MainMenu";
import { askUnit } from "./chrome/UnitPrompt";
import { DimensionLabels } from "./rendering/DimensionLabels";
import { DimensionsDisplay } from "./rendering/DimensionsDisplay";
import { TextEditorOverlay } from "./text/TextEditorOverlay";
import { caretInView, keyboardCovering, textAboveKeyboard } from "./text/KeyboardAvoidance";
import type { Appearance } from "../settings/Appearance";
import type { DrawingSettings } from "./chrome/DrawingSettings";
import type { DrawingExport } from "./export/DrawingExport";
import type { Editor } from "../core/Core";
import { LostFileNotice } from "./chrome/LostFileNotice";
import type { Excalifont } from "./text/Excalifont";
import type { Gpu } from "../WebGPUSupport";

/** The Disk File of the shown Drawing, as the main menu and the notice need it. */
export interface DiskFileControls {
  state(): { file: string; allowed: boolean } | undefined;
  allowSaving(): void;
  stopSaving(): void;
  /** The name of a Disk File that went missing since this was last asked, once. */
  takeLostFile(): string | undefined;
}

/** What a shown Canvas tells its owner. */
export interface CanvasHandlers {
  /** Input or a command reached the editor (the Scene may have changed). */
  edited(): void;
  /** The user asked to go back to the Gallery. */
  back(): void;
  /** The user asked to Open a file (⌘O); not given where the browser cannot. */
  openFile?(): void;
  /** The user asked to Save As… (⇧⌘S); not given where the browser cannot. */
  saveAs?(): void;
  /** The Drawing's Disk File: what the main menu shows and does with it. */
  diskFile?: DiskFileControls;
  /** Tells the Image Files among pasted and dropped images (see `readDrawing`). */
  drawingIn(bytes: Uint8Array): Promise<Uint8Array | undefined>;
  /** What the main menu's Save a Copy and Export do. */
  export: DrawingExport;
  settings: DrawingSettings;
  /** Whether the Canvas and chrome are dark, and when that changes. */
  appearance: Appearance;
}

/**
 * What the setup steps share. Steps show what the editor did with `reach`,
 * add the chrome's `update`s to `updaters` (run by `reach`) and add whatever
 * they hold that must be let go of to `releases`.
 */
interface CanvasContext {
  root: HTMLElement;
  editor: Editor;
  font: Excalifont;
  handlers: CanvasHandlers;
  canvas: HTMLCanvasElement;
  gpuContext: GPUCanvasContext;
  renderer: CanvasRenderer;
  sync: SceneSync;
  dimensions: DimensionsDisplay;
  dimensionLabels: DimensionLabels;
  textView: TextEditorOverlay;
  /** The last pointer position on the Canvas; none while it is off it. */
  pointer: { x: number; y: number } | undefined;
  /** Set when stopped: what finishes later is dropped. */
  gone: boolean;
  isDark: () => boolean;
  /** Shows whatever the editor did with an input or command; `typed` if text was typed. */
  reach: (typed?: boolean) => void;
  updaters: (() => void)[];
  releases: (() => void)[];
}

/** The chrome the later steps place, feed input to or size. */
interface Chrome {
  elements: HTMLElement[];
  toolbar: Toolbar;
  properties: PropertiesPanel;
  phone: PhoneChrome;
  clipboard: CanvasClipboard;
  exportDialog: ExportDialog;
  contextMenu: ContextMenu;
  images: ImageSink;
}

/** Where images from the file picker, a drop or a paste go: prepared asynchronously, inserted once ready. */
interface ImageSink {
  images(sources: Uint8Array[], at?: { x: number; y: number }): void;
}

/**
 * Puts a canvas that fills `root` and the chrome over it, draws `editor`'s
 * Scene on the canvas and forwards the input on it to the editor, as the Swift
 * `CanvasMetalView` does: after every input or command the Scene (if its
 * revision moved), the viewport, the cursor and the chrome are shown again.
 * Returns what stops it all, for when the Drawing is left, and `refresh`, to
 * show the Scene again after something besides input changed it (Sync).
 */
export function showCanvas(
  root: HTMLElement,
  gpu: Gpu,
  editor: Editor,
  font: Excalifont,
  handlers: CanvasHandlers,
): { stop: () => void; refresh: () => void } {
  const ctx = setUpRenderer(root, gpu, editor, font, handlers);
  setUpTextView(ctx);
  const chrome = setUpChrome(ctx);
  setUpInput(ctx, chrome);
  root.replaceChildren(ctx.canvas, ctx.dimensionLabels.element, ...chrome.elements);
  setUpSync(ctx, chrome);

  const stop = () => {
    for (const release of ctx.releases) release();
    ctx.gone = true;
    disposeRendering(ctx);
    ctx.gpuContext.unconfigure();
    root.replaceChildren();
  };
  return { stop, refresh: () => ctx.reach() };
}

/** The canvas, its renderer (drawing on demand), and what shows the Scene on it. */
function setUpRenderer(
  root: HTMLElement,
  gpu: Gpu,
  editor: Editor,
  font: Excalifont,
  handlers: CanvasHandlers,
): CanvasContext {
  const canvas = document.createElement("canvas");
  const gpuContext = canvas.getContext("webgpu")!;
  const isDark = () => handlers.appearance.isDark;
  editor.setDarkMode(isDark());

  const dimensionLabels = new DimensionLabels();
  const rendering = () =>
    makeRendering(gpu.device, gpuContext, editor, font, dimensionLabels, () => ctx.gone);
  const ctx: CanvasContext = {
    root,
    editor,
    font,
    handlers,
    canvas,
    gpuContext,
    ...rendering(),
    dimensionLabels,
    textView: new TextEditorOverlay(),
    pointer: undefined,
    gone: false,
    isDark,
    reach: (typed = false) => {
      // Panning moves the Text view too: shown once more.
      if (syncTextView(ctx, typed)) syncTextView(ctx, false);
      ctx.sync.sync();
      ctx.dimensions.sync();
      handlers.edited();
      for (const update of ctx.updaters) update();
      // What a press would do may change with any input or command (a Tool,
      // the space bar, a drag).
      if (ctx.pointer) canvas.style.cursor = cssCursor(editor.cursor(ctx.pointer.x, ctx.pointer.y));
    },
    updaters: [],
    releases: [],
  };
  // A lost device takes its resources with it: all of them are made again.
  ctx.releases.push(
    gpu.onRestored(() => {
      disposeRendering(ctx);
      Object.assign(ctx, rendering());
      ctx.dimensions.sync();
    }),
  );
  return ctx;
}

/** What holds resources of one GPU device. */
type Rendering = Pick<CanvasContext, "renderer" | "sync" | "dimensions">;

/** A renderer on `device` drawing into `gpuContext`, showing the editor's Scene. */
function makeRendering(
  device: GPUDevice,
  gpuContext: GPUCanvasContext,
  editor: Editor,
  font: Excalifont,
  dimensionLabels: DimensionLabels,
  gone: () => boolean,
): Rendering {
  const format = navigator.gpu.getPreferredCanvasFormat();
  gpuContext.configure({ device, format, alphaMode: "opaque" });
  const renderer = new CanvasRenderer(device, format, font);
  renderer.files = editor;

  // On demand: one frame per request, however many changes asked for it.
  let scheduled = false;
  renderer.onNeedsDisplay = () => {
    if (scheduled) return;
    scheduled = true;
    requestAnimationFrame(() => {
      scheduled = false;
      // Disposing the renderer takes `onNeedsDisplay` away.
      if (gone() || !renderer.onNeedsDisplay) return;
      renderer.renderFrame(gpuContext.getCurrentTexture(), window.devicePixelRatio);
    });
  };
  const sync = new SceneSync(editor, renderer);
  sync.showScene();
  return { renderer, sync, dimensions: new DimensionsDisplay(editor, renderer, dimensionLabels) };
}

function disposeRendering({ renderer, sync, dimensions }: CanvasContext): void {
  renderer.dispose();
  sync.dispose();
  dimensions.dispose();
}

/**
 * Shows the Text view where the core says, or takes it away if no text is
 * edited; like the viewport it follows panning and zooming. Moves a text
 * the on-screen keyboard covers to the middle of the room above it and, if
 * `followCaret` (it was typed in), pans a caret out of view just into it, as
 * Excalidraw does. Both only pan the viewport (and do not pan back
 * afterwards). Returns whether it panned.
 */
function syncTextView(ctx: CanvasContext, followCaret: boolean): boolean {
  const { editor, textView, canvas } = ctx;
  const shown = editor.textEditor();
  if (!shown) {
    textView.hide();
    return false;
  }
  textView.show(shown, ctx.root);
  const visual = window.visualViewport;
  const caret = textView.caret(shown, ctx.font);
  if (!visual || !caret) return false;
  const bounds = canvas.getBoundingClientRect();
  const keyboard = keyboardCovering(bounds, visual, document.documentElement.clientHeight);
  const top = Math.max(0, visual.offsetTop - bounds.y);
  const room = { x: 0, y: top, width: bounds.width, height: bounds.height - top };
  const panned =
    textAboveKeyboard(keyboard, top, shown, caret, editor.viewport()) ??
    (followCaret ? caretInView(room, caret, editor.viewport()) : undefined);
  if (!panned) return false;
  editor.setViewport(panned);
  return true;
}

/** What typing in the Text view and leaving it do to the editor. */
function setUpTextView(ctx: CanvasContext): void {
  const { editor, textView } = ctx;
  textView.onChange = (text) => {
    editor.setEditingText(text);
    ctx.reach(true);
  };
  textView.onEnd = () => {
    editor.commitText();
    ctx.reach();
  };
  ctx.releases.push(() => textView.hide());
}

/** The toolbars, panels and menus, each feeding the editor and updated by `reach`. */
function setUpChrome(ctx: CanvasContext): Chrome {
  const { editor, handlers, textView, isDark } = ctx;
  const reach = () => ctx.reach();
  const zoomControls = new ZoomControls(editor, reach);
  const zoomMenu = new ZoomMenu(editor, reach);
  const undoRedo = new UndoRedoControls(editor, reach);
  const images: ImageSink = {
    images: (sources, at) =>
      void insertImages(editor, sources, at, {
        drawing: handlers.drawingIn,
        gone: () => ctx.gone,
      }).then((inserted) => {
        if (inserted && !ctx.gone) ctx.reach();
      }),
  };
  const clipboard = new CanvasClipboard(editor, navigator.clipboard, { ...images, changed: reach });
  const insertFromPicker = () => void pickImages(images);
  const penMode = {
    detected: () => handlers.settings.pencilDetected(),
    on: () => handlers.settings.pencilOnlyDrawing(editor),
    set: (on: boolean) => handlers.settings.setPencilOnlyDrawing(editor, on),
  };
  const toolbar = new Toolbar(editor, reach, insertFromPicker, penMode);
  const properties = new PropertiesPanel(editor, reach, isDark);
  const phone = new PhoneChrome(editor, reach, isDark, insertFromPicker, penMode);
  // The properties' chrome leaves the focus in the Text view, as the native
  // app's does: a property picked while typing styles the text being edited,
  // which stays open (the core's rule), where the Text view's blur would
  // commit it first. Fields still take the focus.
  const keepTextViewFocus = (e: MouseEvent) => {
    if (textView.isOpen && !(e.target instanceof HTMLInputElement)) e.preventDefault();
  };
  properties.element.addEventListener("mousedown", keepTextViewFocus);
  phone.element.addEventListener("mousedown", keepTextViewFocus);
  const exportDialog = new ExportDialog(handlers.export);
  const contextMenu = new ContextMenu();
  const notice = new LostFileNotice();
  const mainMenu = new MainMenu({
    saveCopy: () => void handlers.export.saveCopy(),
    saveAs: handlers.saveAs,
    diskFile: () => handlers.diskFile?.state(),
    allowSaving: () => handlers.diskFile?.allowSaving(),
    stopSaving: () => handlers.diskFile?.stopSaving(),
    exportImage: () => void exportDialog.open(),
    canExport: () => editor.elementCount() > 0,
    pencilOnlyDrawing: () => handlers.settings.pencilOnlyDrawing(editor),
    setPencilOnlyDrawing: (on) => {
      handlers.settings.setPencilOnlyDrawing(editor, on);
      reach();
    },
    showDimensions: () => handlers.settings.showDimensions(editor),
    setShowDimensions: (on) => {
      handlers.settings.setShowDimensions(editor, on);
      reach();
    },
    canSetUnit: () => editor.canSetUnit(),
    canResetUnit: () => editor.unit() !== 1,
    askUnit: () => {
      askUnit(editor);
      reach();
    },
    resetUnit: () => {
      editor.resetUnit();
      reach();
    },
  });
  ctx.updaters.push(
    () => zoomControls.update(),
    () => zoomMenu.update(),
    () => undoRedo.update(),
    () => toolbar.update(),
    () => properties.update(),
    () => phone.update(),
    () => mainMenu.update(),
    () => notice.update(handlers.diskFile?.takeLostFile()),
  );
  ctx.releases.push(
    () => mainMenu.dispose(),
    () => zoomMenu.dispose(),
    () => exportDialog.element.close(),
    () => contextMenu.hide(),
    () => notice.dispose(),
  );

  // The phone's zoom menu shares the main menu's island, to its left.
  const topRight = document.createElement("div");
  topRight.className = "top-right";
  topRight.append(zoomMenu.element, mainMenu.element);
  const back = document.createElement("button");
  back.type = "button";
  back.className = "back-to-gallery";
  back.innerHTML = `<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 5l-7 7 7 7"/></svg>`;
  back.setAttribute("aria-label", "Back to Drawings");
  back.title = "Back to Drawings";
  back.addEventListener("click", () => handlers.back());
  const bottomLeft = document.createElement("div");
  bottomLeft.className = "bottom-left";
  bottomLeft.append(zoomControls.element, undoRedo.element);
  const elements = [
    back,
    toolbar.element,
    properties.element,
    phone.element,
    topRight,
    bottomLeft,
    contextMenu.element,
    exportDialog.element,
    notice.element,
  ];
  return { elements, toolbar, properties, phone, clipboard, exportDialog, contextMenu, images };
}

/** Pointer, keyboard, context menu, image drops and the clipboard, forwarded to the editor. */
function setUpInput(ctx: CanvasContext, chrome: Chrome): void {
  const { editor, handlers, canvas } = ctx;
  const { clipboard, contextMenu } = chrome;
  /** The entries, each showing what it did to the editor. */
  const wrapped = (entries: MenuEntry[]): MenuEntry[] =>
    entries.map((entry) => ({
      ...entry,
      children: entry.children && wrapped(entry.children),
      run:
        entry.run &&
        (() => {
          const done = entry.run!();
          ctx.reach();
          return done;
        }),
    }));
  const send =
    <A extends unknown[]>(forward: (...args: A) => void) =>
    (...args: A) => {
      forward(...args);
      ctx.reach();
    };
  const input = new CanvasInput(canvas, {
    pointer: send((e) => {
      ctx.pointer = { x: e.x, y: e.y };
      editor.pointer(e);
    }),
    scroll: send((e) => editor.scroll(e)),
    magnify: send((e) => editor.magnify(e)),
    setPanKey: send((held) => editor.setPanKey(held)),
    shortcut: ({ key, modifiers }) => {
      const file = fileCommandOf({ key, modifiers });
      // Without a way to Open (the browser has no file picker) ⌘O stays the browser's.
      if (file === FileCommand.Open && !handlers.openFile) return false;
      if (file === FileCommand.SaveAs && !handlers.saveAs) return false;
      if (file === FileCommand.Open) handlers.openFile!();
      else if (file === FileCommand.SaveAs) handlers.saveAs!();
      else if (file === FileCommand.SaveCopy) void handlers.export.saveCopy();
      else if (file === FileCommand.Export) void chrome.exportDialog.open();
      if (file !== undefined) return true;
      const handled = editor.pressKey(key, modifiers);
      if (handled) ctx.reach();
      return handled;
    },
    contextMenu: (x, y, kind) => {
      // Selecting what is pressed is the core's: the chrome shows it.
      const entries = openContextMenu(editor, clipboard, { x, y }, kind);
      ctx.reach();
      if (!entries) return;
      const bounds = canvas.getBoundingClientRect();
      contextMenu.show(wrapped(entries), bounds.left + x, bounds.top + y);
    },
    // Only the Canvas (a highlight, the next point of a line) and the
    // cursor follow a hover: the chrome has nothing to show for it.
    hover: (x, y, kind, modifiers) => {
      ctx.pointer = { x, y };
      editor.hover(x, y, kind, modifiers);
      ctx.sync.sync();
      ctx.dimensions.sync();
      canvas.style.cursor = cssCursor(editor.cursor(x, y));
    },
    // Off the Canvas, a paste from the keyboard lands in the middle of the view.
    endHover: () => {
      ctx.pointer = undefined;
      editor.endHover();
      ctx.sync.sync();
      ctx.dimensions.sync();
    },
  });
  const imageInput = new ImageInput(canvas, chrome.images);
  ctx.releases.push(
    () => input.dispose(),
    () => imageInput.dispose(),
    clipboard.listen(document, () => ctx.pointer),
  );
}

/**
 * Keeps what is shown right as the canvas is resized, the pixel ratio, the
 * on-screen keyboard or the appearance change; then shows it once.
 */
function setUpSync(ctx: CanvasContext, chrome: Chrome): void {
  const { editor, canvas } = ctx;
  const { toolbar, properties, phone } = chrome;
  // With its first size the Drawing shows its content, even if it was left
  // (or made elsewhere) with none in view.
  let hasRevealedContent = false;
  const resize = () => {
    const ratio = window.devicePixelRatio;
    canvas.width = Math.max(1, Math.round(canvas.clientWidth * ratio));
    canvas.height = Math.max(1, Math.round(canvas.clientHeight * ratio));
    editor.setViewSize(canvas.clientWidth, canvas.clientHeight);
    if (!hasRevealedContent && canvas.clientWidth > 0 && canvas.clientHeight > 0) {
      hasRevealedContent = true;
      editor.revealContent();
    }
    ctx.renderer.paperColor = editor.canvasColor();
    properties.place(canvas.clientWidth, canvas.clientHeight, toolbar.element.offsetWidth);
    phone.place(canvas.clientWidth);
    ctx.reach();
    ctx.renderer.onNeedsDisplay?.();
  };
  // The keyboard coming up or going shrinks or grows the visual viewport.
  const visual = window.visualViewport;
  const keyboardChanged = () => {
    if (syncTextView(ctx, false)) ctx.reach();
  };
  visual?.addEventListener("resize", keyboardChanged);
  // Dark mode is display only: the Scene, Selection, Text view and history stay
  // as they are; what is shown is made again in the new colours.
  const stopFollowingAppearance = ctx.handlers.appearance.subscribe(() => {
    editor.setDarkMode(ctx.isDark());
    ctx.sync.showScene();
    ctx.reach();
  });
  const resizing = new ResizeObserver(resize);
  resizing.observe(canvas);
  // The pixel ratio also changes on its own, when the window moves to a
  // screen of another scale; the canvas keeps its size then.
  let stopWatchingPixelRatio = () => {};
  const watchPixelRatio = () => {
    const query = matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
    const changed = () => {
      resize();
      watchPixelRatio();
    };
    query.addEventListener("change", changed, { once: true });
    stopWatchingPixelRatio = () => query.removeEventListener("change", changed);
  };
  watchPixelRatio();
  ctx.releases.push(
    stopFollowingAppearance,
    () => visual?.removeEventListener("resize", keyboardChanged),
    () => resizing.disconnect(),
    () => stopWatchingPixelRatio(),
  );
  resize();
}

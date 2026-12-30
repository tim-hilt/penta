import load, {
  Alignment,
  Block,
  BookmarkStore,
  ColorKind,
  CommandAppearance,
  CommandContext,
  CommandSearch,
  Cursor,
  DayName,
  Direction,
  Distribution,
  Edges,
  Editor as WasmEditor,
  ExportScope,
  FillPattern,
  FilterSortKey,
  Font,
  FontSize,
  Inline,
  LineStyle,
  NoteStore,
  PointerButton,
  PointerKind,
  PointerPhase,
  Sloppiness,
  StrokeWidth,
  TaskQuickAdd,
  TaskStore,
  TextAlign,
  Tool,
  Urgency,
  ZOrder,
  accentShades,
  colorFromHex,
  darkModeColor,
  defaultAccent,
  extractDetails,
  bookmarksFolder,
  bookmarksTextFiles,
  firstMatch,
  highlightPalette,
  attachmentEncoding,
  attachmentTargets,
  completeTag,
  insertAttachment,
  importImage,
  isAttachmentFile,
  isDocumentAddress,
  isValidTag,
  ligatures,
  notesFolder,
  notesTextFiles,
  paletteColorName,
  paletteGrid,
  paletteShades,
  paletteTopPicks,
  parseDescription,
  parseTitle,
  pasteLink,
  pictureHeaderLength,
  pictureMimeType,
  renameTag,
  rawRange,
  readArticle,
  returnAt,
  rowPreview,
  shiftItems,
  sortKeys,
  stripForbiddenTagCharacters,
  tasksFolder,
  tasksTextFiles,
  titleText,
  toggleInline,
  typedAddress,
  typedQuery,
  areSameDrawing,
  claimItemIds,
  drawingItemId,
  drawingFileName,
  drawingNames,
  imageFileName,
  isImageFile,
  drawingNameFromFile,
  untitledDrawingName,
  drawingCopyName,
  freeDrawingName,
  dueLabel as coreDueLabel,
  drawingWithItemId,
  embedDrawing,
  exchangeWithDiskFile,
  extractDrawing,
  isDrawing,
  newItemId,
  type DiskExchange,
  type EmbeddedDrawing,
  type DimensionLabel,
  type ImageFile,
  type Properties,
  type Property as WasmProperty,
  type TextEditor,
  type ViewportState as Viewport,
  type SyncFolder,
  SyncRound,
  SyncSchedule,
  syncFolders,
} from "../../generated/penta.js";
import { type TextMeasurer } from "../drawings/text/Typeface";
import {
  type GeometryBuffers,
  type GeometrySource,
  MemoryViews,
  readGeometry,
} from "../drawings/rendering/GeometryBuffers";

export type {
  ArticleComment,
  ArticleHighlight,
  ArticleMatch,
  Bookmark,
  CommandAction,
  CommandRow,
  Details,
  DimensionLabel,
  DiskExchange,
  DownloadedImage,
  EmbeddedDrawing,
  ImageFile,
  InlineSpan,
  LinkSpan,
  Palette,
  Properties,
  QuickShortcut,
  Sections,
  TextEditor,
  ViewportState as Viewport,
} from "../../generated/penta.js";

export {
  Alignment,
  Block,
  BookmarkStore,
  ColorKind,
  CommandAppearance,
  CommandContext,
  CommandSearch,
  Cursor,
  DayName,
  Direction,
  Distribution,
  Edges,
  ExportScope,
  FillPattern,
  FilterSortKey,
  Font,
  FontSize,
  Inline,
  LineStyle,
  NoteStore,
  PointerButton,
  PointerKind,
  PointerPhase,
  Sloppiness,
  StrokeWidth,
  TaskQuickAdd,
  TaskStore,
  TextAlign,
  Tool,
  Urgency,
  ZOrder,
  accentShades,
  colorFromHex,
  darkModeColor,
  coreDueLabel,
  defaultAccent,
  extractDetails,
  bookmarksFolder,
  bookmarksTextFiles,
  firstMatch,
  highlightPalette,
  attachmentEncoding,
  attachmentTargets,
  completeTag,
  insertAttachment,
  importImage,
  drawingFileName,
  drawingNames,
  imageFileName,
  isImageFile,
  drawingNameFromFile,
  untitledDrawingName,
  drawingCopyName,
  freeDrawingName,
  isAttachmentFile,
  isDocumentAddress,
  isValidTag,
  ligatures,
  notesFolder,
  notesTextFiles,
  paletteColorName,
  paletteGrid,
  paletteShades,
  paletteTopPicks,
  parseDescription,
  parseTitle,
  pasteLink,
  pictureHeaderLength,
  pictureMimeType,
  renameTag,
  rawRange,
  readArticle,
  returnAt,
  rowPreview,
  shiftItems,
  sortKeys,
  stripForbiddenTagCharacters,
  tasksFolder,
  tasksTextFiles,
  titleText,
  toggleInline,
  typedAddress,
  typedQuery,
};

/** One property to set, on the Selection and as the style of the next Element. */
export type Property =
  | { strokeColor: string }
  | { backgroundColor: string }
  | { fillStyle: FillPattern }
  | { strokeWidth: StrokeWidth }
  | { strokeStyle: LineStyle }
  | { sloppiness: Sloppiness }
  | { edges: Edges }
  | { opacity: number }
  | { font: Font }
  | { fontSize: FontSize }
  | { textAlign: TextAlign };

/** `property` as the core takes it. */
function wasmProperty(property: Property): WasmProperty {
  if ("strokeColor" in property) return { tag: "StrokeColor", field0: property.strokeColor };
  if ("backgroundColor" in property) {
    return { tag: "BackgroundColor", field0: property.backgroundColor };
  }
  if ("fillStyle" in property) return { tag: "FillStyle", field0: property.fillStyle };
  if ("strokeWidth" in property) return { tag: "StrokeWidth", field0: property.strokeWidth };
  if ("strokeStyle" in property) return { tag: "StrokeStyle", field0: property.strokeStyle };
  if ("sloppiness" in property) return { tag: "Sloppiness", field0: property.sloppiness };
  if ("edges" in property) return { tag: "Edges", field0: property.edges };
  if ("opacity" in property) return { tag: "Opacity", field0: property.opacity };
  if ("font" in property) return { tag: "Font", field0: property.font };
  if ("fontSize" in property) return { tag: "FontSize", field0: property.fontSize };
  return { tag: "TextAlign", field0: property.textAlign };
}

/** What a PNG export shows: the geometry of it and the rectangle of the Scene, in Scene units, that the image is of. Free the geometry when done. */
export interface ImageExport {
  geometry: Geometry;
  x: number;
  y: number;
  width: number;
  height: number;
}

/** The Dimensions of a resize or drawn shape to show over the overlay. */
export interface Dimensions {
  /** Dimension lines and end ticks in Scene coordinates, made for the current zoom. */
  geometry: Geometry;
  /** The numbers, to draw in the system font over the geometry. */
  labels: DimensionLabel[];
  /** The colour of the numbers as `0xRRGGBBAA`, drawn at `opacity`. */
  color: number;
  opacity: number;
}

/** Which Context menu the core says a long-press opens; for an Element, what Group and Ungroup would do. */
export type ContextMenuKind =
  | { element: true; canGroup: boolean; canUngroup: boolean }
  | { element: false };

/** Modifier keys held while an event happened. */
export interface Modifiers {
  shift: boolean;
  ctrl: boolean;
  alt: boolean;
  /** Command on Apple platforms, the Windows key elsewhere. */
  meta: boolean;
}

/** One step in the life of a pointer; the core's `PointerEvent` (ADR-0006). */
export interface CorePointerEvent {
  id: number;
  phase: PointerPhase;
  /** Points from the Canvas's top-left corner, y down. */
  x: number;
  y: number;
  kind: PointerKind;
  button: PointerButton;
  /** `0..1`; `0.5` where the device does not report pressure. */
  pressure: number;
  /** Seconds on a monotonic clock. */
  timestamp: number;
  modifiers: Modifiers;
}

/** A scroll wheel or trackpad scroll: how far the content should move, in view points. */
export interface CoreScrollEvent {
  x: number;
  y: number;
  dx: number;
  dy: number;
  modifiers: Modifiers;
}

/** A trackpad pinch: the relative change of zoom since the previous event. */
export interface CoreMagnifyEvent {
  x: number;
  y: number;
  magnification: number;
}

const modifierBits = ({ shift, ctrl, alt, meta }: Modifiers) =>
  (shift ? 1 : 0) | (ctrl ? 2 : 0) | (alt ? 4 : 0) | (meta ? 8 : 0);

/** The wasm core, loaded. */
export interface Core {
  memory: WebAssembly.Memory;
  makeEditor(): Editor;
  /** Whether the two Drawing files are the same Drawing: they share Elements, or both are empty. */
  areSameDrawing(a: Uint8Array, b: Uint8Array): boolean;
  /** The Item ID of the Drawing file, `undefined` if it holds none (or is no Drawing). */
  drawingItemId(bytes: Uint8Array): string | undefined;
  /** The Drawing file with `itemId` as its Item ID; throws if it is no Drawing or `itemId` is no Item ID. */
  drawingWithItemId(bytes: Uint8Array, itemId: string): Uint8Array;
  /**
   * Decides the exchange of the Drawing `app` with its Disk File `disk`
   * (`undefined` if gone), given the bytes at the last exchange (`undefined`
   * on the first one). Does no I/O.
   */
  exchangeWithDiskFile(
    app: Uint8Array,
    disk: Uint8Array | undefined,
    lastExchanged: Uint8Array | undefined,
  ): DiskExchange;
  /** `png` with the zlib-deflated Drawing embedded (replacing one that is there); `undefined` if `png` is no PNG. */
  embedDrawing(png: Uint8Array, deflated: Uint8Array): Uint8Array | undefined;
  /** The Drawing embedded in `png`; `undefined` if there is none. */
  extractDrawing(png: Uint8Array): EmbeddedDrawing | undefined;
  /** Whether `bytes` are a Drawing file. */
  isDrawing(bytes: Uint8Array): boolean;
  /** A new Item ID. */
  newItemId(): string;
  /**
   * The new Item IDs that Items need, given the ones they hold now, oldest
   * first (`undefined`: holds none): `undefined` where the Item keeps its own, a new Item ID
   * where it has none or the same as an older Item.
   */
  claimItemIds(oldestFirst: (string | undefined)[]): (string | undefined)[];
  /**
   * Every Sync folder of the server, in the order a step Syncs them, each with
   * its protocol and a step starting at `nowMs` (milliseconds since the epoch).
   * Throws if the URL is not https. Free each folder's `dav` and `run` when done.
   */
  syncFolders(url: string, username: string, password: string, nowMs: number): SyncFolder[];
  /** The steps of all Sync folders together. Free it when done. */
  syncRound(): SyncRound;
  /** When Sync steps run, in front with a step due at `now` (milliseconds on any clock). Free it when done. */
  syncSchedule(now: number): SyncSchedule;
}

/** Where the wasm comes from: its URL, a response for it, its bytes or a compiled module. */
export type WasmSource = string | URL | Request | Response | BufferSource | WebAssembly.Module;

/** Streams a response that says it is wasm into a module; reads any other as bytes. */
async function compile(source: WasmSource): Promise<BufferSource | WebAssembly.Module> {
  if (typeof source === "string" || source instanceof URL || source instanceof Request) {
    source = await fetch(source);
  }
  if (!(source instanceof Response)) return source;
  return source.headers.get("Content-Type") === "application/wasm"
    ? WebAssembly.compileStreaming(source)
    : source.arrayBuffer();
}

/**
 * Loads the wasm from a URL, bytes or a compiled module. Editors measure text
 * with `measurer`; without one, labels keep the lines saved in the file.
 */
export async function loadCore(
  source: WasmSource | Promise<WasmSource>,
  measurer?: TextMeasurer,
): Promise<Core> {
  const exports = await load(await compile(await source));
  const memory = exports.memory as WebAssembly.Memory;
  const views = new MemoryViews(memory);
  return {
    memory,
    makeEditor() {
      const editor = new WasmEditor();
      if (measurer) editor.setTextMeasurer(measurer);
      return new Editor(editor, views);
    },
    areSameDrawing: (a, b) => areSameDrawing(a, b),
    drawingItemId: (bytes) => drawingItemId(bytes),
    drawingWithItemId: (bytes, itemId) => drawingWithItemId(bytes, itemId),
    exchangeWithDiskFile: (app, disk, lastExchanged) =>
      exchangeWithDiskFile(app, disk, lastExchanged),
    embedDrawing: (png, deflated) => embedDrawing(png, deflated),
    extractDrawing: (png) => extractDrawing(png),
    isDrawing: (bytes) => isDrawing(bytes),
    newItemId: () => newItemId(),
    claimItemIds: (oldestFirst) => claimItemIds(oldestFirst),
    syncFolders: (url, username, password, nowMs) => syncFolders(url, username, password, nowMs),
    syncRound: () => new SyncRound(),
    syncSchedule: (now) => new SyncSchedule(now),
  };
}

/**
 * The core's editor, mirroring the Swift client's view of `Editor`. Free it
 * when done: wasm memory is not garbage collected.
 */
export class Editor {
  constructor(
    private readonly inner: WasmEditor,
    private readonly views: MemoryViews,
  ) {}

  /** Replaces the Scene with the Drawing in `bytes`; throws if it is not one. */
  load(bytes: Uint8Array): void {
    this.inner.load(bytes);
  }

  /** The Scene as `.excalidraw` file content. */
  save(): Uint8Array {
    return this.inner.save();
  }

  /**
   * Takes in `bytes`, the Drawing as Sync rewrote its file, by merging them
   * Element by Element into the Scene: no undo step, and Selection, Text view
   * and viewport stay; an Element being dragged, drawn or edited keeps its
   * local version. Throws, changing nothing, if `bytes` are not a Drawing.
   */
  mergeSynced(bytes: Uint8Array): void {
    this.inner.mergeSynced(bytes);
  }

  elementCount(): number {
    return this.inner.elementCount();
  }

  viewport(): Viewport {
    return this.inner.viewport();
  }

  setViewport(viewport: Viewport): void {
    this.inner.setViewport(viewport);
  }

  /** Differs from before whenever the Scene changed. */
  revision(): number {
    return this.inner.revision();
  }

  zoomIn(): void {
    this.inner.zoomIn();
  }

  zoomOut(): void {
    this.inner.zoomOut();
  }

  /** Back to 100 % around the middle of the view. */
  resetZoom(): void {
    this.inner.resetZoom();
  }

  zoomToFit(): void {
    this.inner.zoomToFit();
  }

  /** Frames all shown Elements if none is in view: once after opening. */
  revealContent(): void {
    this.inner.revealContent();
  }

  tool(): Tool {
    return this.inner.tool();
  }

  setTool(tool: Tool): void {
    this.inner.setTool(tool);
  }

  /** Whether the Tool stays after a shape is drawn. */
  toolLock(): boolean {
    return this.inner.toolLock();
  }

  setToolLock(locked: boolean): void {
    this.inner.setToolLock(locked);
  }

  /** Performs the Command the core binds to `key` (`"r"`, `"1"`, `"["`, `"backspace"`, `"escape"`, `"enter"`; the character typed without Shift) with `modifiers`, where `meta` is the primary modifier (⌘ or Ctrl, see `KeyboardShortcuts`); whether there is one. */
  pressKey(key: string, modifiers: Modifiers): boolean {
    return this.inner.pressKey(key, modifierBits(modifiers));
  }

  /** The clipboard text (Excalidraw's clipboard JSON) for copying the Selection; `undefined` with nothing selected. */
  copySelection(): string | undefined {
    return this.inner.copySelection();
  }

  /** Copies the Selection and deletes it (one undo step); `undefined`, and nothing deleted, with nothing selected. */
  cutSelection(): string | undefined {
    return this.inner.cutSelection();
  }

  /** Pastes `text` if it is Excalidraw clipboard JSON, around `at` (view points) or in the middle of the view; whether it was. */
  paste(text: string, at?: { x: number; y: number }): boolean {
    return at ? this.inner.pasteAt(text, at.x, at.y) : this.inner.paste(text);
  }

  /** Whether there is something to undo; changes after any input or command. */
  canUndo(): boolean {
    return this.inner.canUndo();
  }

  canRedo(): boolean {
    return this.inner.canRedo();
  }

  undo(): void {
    this.inner.undo();
  }

  redo(): void {
    this.inner.redo();
  }

  /** Differs from before whenever `overlay()` may: also on zoom, never on a pan. */
  overlayRevision(): number {
    return this.inner.overlayRevision();
  }

  /** What is drawn over the Scene, made for the current zoom. */
  overlay(): Geometry {
    return new Geometry(this.inner.overlay(), this.views);
  }

  /** Forwards a step of a finger, pen or mouse. Allocates nothing: the call is numbers only. */
  pointer(e: CorePointerEvent): void {
    this.inner.pointer(
      e.id,
      e.phase,
      e.x,
      e.y,
      e.kind,
      e.button,
      e.pressure,
      e.timestamp,
      modifierBits(e.modifiers),
    );
  }

  scroll(e: CoreScrollEvent): void {
    this.inner.scroll(e.x, e.y, e.dx, e.dy, modifierBits(e.modifiers));
  }

  magnify(e: CoreMagnifyEvent): void {
    this.inner.magnify(e.x, e.y, e.magnification);
  }

  /** The space bar went down (`true`) or up; the core pans with it held. */
  setPanKey(held: boolean): void {
    this.inner.setPanKey(held);
  }

  /** A mouse or pen hovers at the view point `(x, y)`, no button down, with `modifiers` held. */
  hover(x: number, y: number, kind: PointerKind, modifiers: Modifiers): void {
    this.inner.hover(x, y, kind, modifierBits(modifiers));
  }

  /** Nothing hovers over the Canvas any more. */
  endHover(): void {
    this.inner.endHover();
  }

  /** The cursor the core wants at the view point `(x, y)`. */
  cursor(x: number, y: number): Cursor {
    return this.inner.cursor(x, y);
  }

  /** Reports the Canvas size in points; call on start and on every resize. */
  setViewSize(width: number, height: number): void {
    this.inner.setViewSize(width, height);
  }

  setDarkMode(on: boolean): void {
    this.inner.setDarkMode(on);
  }

  /** The Canvas colour as `0xRRGGBBAA`. */
  canvasColor(): number {
    return this.inner.canvasColor();
  }

  geometry(): Geometry {
    return new Geometry(this.inner.geometry(), this.views);
  }

  /** The `.excalidraw` file of `scope`: the Selection's Elements with their Labels and files, or the whole Drawing; `undefined` if the Selection is empty. */
  drawingOf(scope: ExportScope): Uint8Array | undefined {
    return this.inner.drawingOf(scope);
  }

  /** The ids of the selected Elements. */
  selection(): string[] {
    return this.inner.selection();
  }

  /** Puts `images` in the middle of the view, or around `at` (view points) where they were dropped; one undo step, and they become the Selection. */
  insertImages(images: ImageFile[], at?: { x: number; y: number }): void {
    if (at) this.inner.insertImagesAt(images, at.x, at.y);
    else this.inner.insertImages(images);
  }

  /** The bytes of the image file `id` as stored in the Drawing; `undefined` if there is none. */
  fileBytes(id: string): Uint8Array | undefined {
    return this.inner.fileBytes(id);
  }

  /** The id of the image file of the Selection if it is exactly one image; `undefined` otherwise. */
  selectedImage(): string | undefined {
    return this.inner.selectedImage();
  }

  /** What to rasterise for a PNG of `scope`; `undefined` if there is nothing to export. */
  export(scope: ExportScope): ImageExport | undefined {
    const inner = this.inner.export(scope);
    if (!inner) return undefined;
    return { ...inner, geometry: new Geometry(inner.geometry, this.views) };
  }

  /** Whether Pencil-only drawing is on; the first Pencil input may turn it on, so read it after input. */
  pencilOnlyDrawing(): boolean {
    return this.inner.pencilOnlyDrawing();
  }

  /** The user's choice or the stored one; Pencil input no longer turns it on by itself after that. */
  setPencilOnlyDrawing(on: boolean): void {
    this.inner.setPencilOnlyDrawing(on);
  }

  /** Whether Dimensions are shown while resizing or drawing; the core never decides this, the client restores its stored choice. */
  showDimensions(): boolean {
    return this.inner.showDimensions();
  }

  setShowDimensions(on: boolean): void {
    this.inner.setShowDimensions(on);
  }

  /** The Dimensions of the resize or drawing in progress; `undefined` when none are shown. Read it when `overlayRevision()` moved. Free its geometry when done. */
  dimensions(): Dimensions | undefined {
    const shown = this.inner.dimensions();
    if (!shown) return undefined;
    return { ...shown, geometry: new Geometry(shown.geometry, this.views) };
  }

  /** The Drawing's Unit: Scene pixels per unit of Dimensions; one until set. */
  unit(): number {
    return this.inner.unit();
  }

  /** Whether `setUnit` can measure: the Selection is one Element or one group. */
  canSetUnit(): boolean {
    return this.inner.canSetUnit();
  }

  /** The selected Element's or group's width (a line's length) in units, to pre-fill the dialog; `undefined` unless `canSetUnit()`. */
  selectionMeasure(): number | undefined {
    return this.inner.selectionMeasure();
  }

  /** Makes the Selection's measure read `value`; one undo step. `false` for a value that is not finite and above zero. */
  setUnit(value: number): boolean {
    return this.inner.setUnit(value);
  }

  /** Makes the Unit one Scene pixel again; one undo step. */
  resetUnit(): void {
    this.inner.resetUnit();
  }

  /** Whether the chrome shows the Properties panel: a drawing Tool is armed, text is edited or something is selected. */
  showsProperties(): boolean {
    return this.inner.showsProperties();
  }

  /** What the Properties panel shows; read it after every input or command. */
  properties(): Properties {
    return this.inner.properties();
  }

  /** Sets a property on the Selection (one undo step) and as the style of the next Element. */
  setProperty(property: Property): void {
    this.inner.setProperty(wasmProperty(property));
  }

  /** The text view to show, `undefined` if no text is edited; read it with the viewport after every input or command. */
  textEditor(): TextEditor | undefined {
    return this.inner.textEditor();
  }

  /** Tells the core what the text view says now. */
  setEditingText(text: string): void {
    this.inner.setEditingText(text);
  }

  /** Ends the editing and keeps the text (one undo step); empty text is not kept. */
  commitText(): void {
    this.inner.commitText();
  }

  /** Ends the editing and keeps the text as it was. */
  cancelText(): void {
    this.inner.cancelText();
  }

  /** Enter: edits the text or the Label of the selected Element. */
  editSelectedText(): void {
    this.inner.editSelectedText();
  }

  duplicate(): void {
    this.inner.duplicate();
  }

  group(): void {
    this.inner.group();
  }

  ungroup(): void {
    this.inner.ungroup();
  }

  selectAll(): void {
    this.inner.selectAll();
  }

  /**
   * A finger or mouse held at the view point `(x, y)`: which Context menu to
   * show (selecting what is pressed), `undefined` if the press means nothing
   * (the Pencil, another Tool, text being edited).
   */
  longPress(x: number, y: number, kind: PointerKind): ContextMenuKind | undefined {
    const menu = this.inner.longPress(x, y, kind);
    if (!menu) return undefined;
    return menu.tag === "Element"
      ? { element: true, canGroup: menu.canGroup, canUngroup: menu.canUngroup }
      : { element: false };
  }

  deleteSelection(): void {
    this.inner.deleteSelection();
  }

  moveInZOrder(how: ZOrder): void {
    this.inner.moveInZOrder(how);
  }

  /** Lines up the Selection's groups and Elements; one undo step. */
  align(how: Alignment): void {
    this.inner.align(how);
  }

  /** Spaces the Selection's groups and Elements evenly; one undo step. */
  distribute(how: Distribution): void {
    this.inner.distribute(how);
  }

  free(): void {
    this.inner.free();
  }
}

/** The core's geometry, read in place from wasm memory. Free it when done. */
export class Geometry implements GeometrySource {
  constructor(
    private readonly inner: ReturnType<WasmEditor["geometry"]>,
    private readonly views: MemoryViews,
  ) {}

  generation(): number {
    return this.inner.generation();
  }

  withBuffers<R>(body: (buffers: GeometryBuffers) => R): R {
    return readGeometry(this.inner, this.views, body);
  }

  free(): void {
    this.inner.free();
  }
}

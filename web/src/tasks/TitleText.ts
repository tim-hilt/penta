import { Inline, ligatures, parseTitle, pasteLink } from "../core/Core";
import { make } from "../Dom";
import { isApplePlatform } from "../drawings/input/KeyboardShortcuts";

/** A formatted span of a Title, plain copy of the core's: `start..end` in UTF-16 units, its first and last `markerLen` being markers. */
export interface TitleSpan {
  kind: Inline;
  start: number;
  end: number;
  markerLen: number;
}

/** A link of a Title, plain copy of the core's: `[text](target)` or a bare address (no markers: text is the whole). */
export interface TitleLink {
  start: number;
  end: number;
  textStart: number;
  textEnd: number;
  target: string;
}

/** The Inline formatting (outer spans first) and links of `title`. */
export function parseTitlePlain(title: string): {
  inlines: TitleSpan[];
  links: TitleLink[];
} {
  const parsed = parseTitle(title);
  // Each getter call copies the spans, so call each once and free what it gave.
  const coreInlines = parsed.inlines;
  const coreLinks = parsed.links;
  const inlines = coreInlines.map(({ kind, start, end, markerLen }) => ({
    kind,
    start,
    end,
    markerLen,
  }));
  const links = coreLinks.map(({ start, end, textStart, textEnd, target }) => ({
    start,
    end,
    textStart,
    textEnd,
    target,
  }));
  for (const span of [...coreInlines, ...coreLinks, parsed]) span.free();
  return { inlines, links };
}

/**
 * The Inline formatting ⌘B, ⌘I or ⌘E (Ctrl off Apple platforms) asks for; none for any
 * other key. On Apple platforms Ctrl-B and Ctrl-E stay the text field's own moves.
 */
export function formatKey(
  event: KeyboardEvent,
  apple = isApplePlatform(navigator.platform),
): Inline | undefined {
  const [primary, other] = apple ? [event.metaKey, event.ctrlKey] : [event.ctrlKey, event.metaKey];
  if (!primary || other || event.altKey || event.shiftKey) return undefined;
  return { b: Inline.Strong, i: Inline.Emphasis, e: Inline.Code }[event.key.toLowerCase()];
}

/**
 * The core's edit for a paste of an address over `selected` text of `text`, which
 * turns the selection into a link; none for an ordinary paste. Cancels the event's
 * own paste when there is an edit.
 */
export function linkPaste(
  event: ClipboardEvent,
  text: string,
  selected: { start: number; end: number } | undefined,
): ReturnType<typeof pasteLink> {
  const pasted = event.clipboardData?.getData("text/plain");
  if (!selected || !pasted) return undefined;
  const edit = pasteLink(text, selected.start, selected.end, pasted);
  if (edit) event.preventDefault();
  return edit;
}

/** What to draw over `start..end` of a text, nested in the ranges it lies in. */
export interface Range {
  start: number;
  end: number;
  element: HTMLElement;
}

/**
 * `spans` as elements, with their markers (class `md-marker`) as ranges of their own;
 * those for which `shown` is true also get `md-shown`, so that the CSS keeps them visible.
 */
export function inlineRanges(
  spans: TitleSpan[],
  shown: (start: number, end: number) => boolean = () => false,
): Range[] {
  return spans.flatMap(({ kind, start, end, markerLen }) => {
    const tag = kind === Inline.Code ? "code" : kind === Inline.Strong ? "strong" : "em";
    const element = make(tag, kind === Inline.Code ? "md-code" : "");
    const marker = () => make("span", shown(start, end) ? "md-marker md-shown" : "md-marker");
    return [
      { start, end, element },
      { start, end: start + markerLen, element: marker() },
      { start: end - markerLen, end, element: marker() },
    ];
  });
}

/**
 * The sequences of `text` to draw as one glyph (`md-lig`, the glyph in `data-glyph`),
 * as ranges over the unchanged text; the CSS draws the glyph where the text is not edited.
 */
export function ligatureRanges(text: string): Range[] {
  return ligatures(text).map((ligature) => {
    const { start, end, glyph } = ligature;
    ligature.free();
    const element = make("span", "md-lig");
    element.dataset.glyph = glyph;
    return { start, end, element };
  });
}

/** The markers of `links` (`[`, `](target)`) as elements; a bare address has none. Those for which `shown` is true also get `md-shown`. */
function linkMarkers(
  links: TitleLink[],
  shown: (start: number, end: number) => boolean = () => false,
): Range[] {
  return links.flatMap(({ start, end, textStart, textEnd }) => {
    const marker = () => make("span", shown(start, end) ? "md-marker md-shown" : "md-marker");
    return [
      { start, end: textStart, element: marker() },
      { start: textEnd, end, element: marker() },
    ].filter((range) => range.end > range.start);
  });
}

/**
 * `links` as elements: the text an `a.md-link` and the markers (class `md-marker`).
 * Where `open` is true for a link, its anchor carries the target in `data-href`, which is what
 * makes it clickable (`openWebLink`); where `shown` is true, the markers also get `md-shown`.
 */
export function linkRanges(
  links: TitleLink[],
  shown: (start: number, end: number) => boolean = () => false,
  open: (start: number, end: number) => boolean = (start, end) => !shown(start, end),
): Range[] {
  const anchors = links.map(({ start, end, textStart, textEnd, target }) => {
    const element = make("a", "md-link");
    if (open(start, end)) element.dataset.href = target;
    return { start: textStart, end: textEnd, element };
  });
  return [...anchors, ...linkMarkers(links, shown)];
}

/**
 * How a Title shows its links: `plain` hides the markers of `[text](url)` and draws no link,
 * `underlined` also underlines the text, `clickable` makes it open the page too.
 */
export type LinkLook = "plain" | "underlined" | "clickable";

/** The Inline formatting and links of a Title as elements. */
export function formatRanges(title: string, look: LinkLook = "plain"): Range[] {
  const { inlines, links } = parseTitlePlain(title);
  const linked =
    look === "plain"
      ? linkMarkers(links)
      : linkRanges(links, undefined, () => look === "clickable");
  return [...inlineRanges(inlines), ...linked];
}

/**
 * `text` as nodes with `ranges` drawn over it. Ranges nest; one that would cross
 * the end of the range it starts in is left out. Equal starts put the longer range outside.
 */
export function drawRanges(text: string, ranges: Range[]): (Node | string)[] {
  const root: (Node | string)[] = [];
  const open: Range[] = [];
  let at = 0;
  const put = (node: Node | string) => {
    const parent = open.at(-1);
    if (parent) parent.element.append(node);
    else root.push(node);
  };
  const flush = (to: number) => {
    if (to > at) put(text.slice(at, to));
    at = Math.max(at, to);
  };
  const sorted = [...ranges].sort((a, b) => a.start - b.start || b.end - a.end);
  for (const range of sorted) {
    while (open.length > 0 && open[open.length - 1].end <= range.start) {
      flush(open[open.length - 1].end);
      open.pop();
    }
    if (open.length > 0 && range.end > open[open.length - 1].end) continue;
    flush(range.start);
    put(range.element);
    open.push(range);
  }
  while (open.length > 0) {
    flush(open[open.length - 1].end);
    open.pop();
  }
  flush(text.length);
  return root;
}

/** A Title as the rows and the Parent line show it: formatted, links as `look` says; the CSS hides its markers (`.md-marker`). */
export function titleNodes(title: string, look: LinkLook = "plain"): (Node | string)[] {
  return drawRanges(title, [...formatRanges(title, look), ...ligatureRanges(title)]);
}

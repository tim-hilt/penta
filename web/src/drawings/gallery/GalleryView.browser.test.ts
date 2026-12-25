import { userEvent } from "vitest/browser";
import { beforeAll, describe, expect, it } from "vitest";
import { loadCore } from "../../core/Core";
import wasmUrl from "../../../generated/penta_web_bg.wasm?url";
import { MemoryStorage } from "../../storage/MemoryStorage";
import { DrawingStore } from "./DrawingStore";
import { Gallery } from "./Gallery";
import { GalleryView } from "./GalleryView";
import { Thumbnails } from "./Thumbnails";

let gallery: Gallery;
beforeAll(async () => {
  const core = await loadCore(fetch(wasmUrl));
  const store = new DrawingStore(new MemoryStorage(), core);
  const thumbnails = new Thumbnails(store, { render: async () => undefined });
  gallery = await Gallery.start(store, core, thumbnails);
});

describe("the folder button", () => {
  it("opens its menu and closes it again", async () => {
    const view = new GalleryView(gallery);
    document.body.append(view.element);
    const button = view.element.querySelector<HTMLButtonElement>(".gallery-folder")!;
    const menu = view.element.querySelector<HTMLElement>(".gallery-folder-menu")!;
    await userEvent.click(button);
    expect(menu.hidden).toBe(false);
    await userEvent.click(button);
    expect(menu.hidden).toBe(true);
    await userEvent.click(button);
    expect(menu.hidden).toBe(false);
    view.dispose();
    view.element.remove();
  });
});

import { describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import { Appearance } from "../settings/Appearance";
import { showCanvas } from "./CanvasView";
import { DrawingSettings } from "./chrome/DrawingSettings";
import { makeRenderHarness } from "./testing/OffscreenRender";

/** A Scene that is of `color` wherever one looks. */
const scene = (color: string) =>
  new TextEncoder().encode(
    `{"type":"excalidraw","version":2,"elements":[{"id":"${color}","type":"rectangle","x":-2000,"y":-2000,"width":4000,"height":4000,"strokeColor":"${color}","backgroundColor":"${color}","fillStyle":"solid","roughness":0,"roundness":null}]}`,
  );

/** The pixel in the middle of what the browser shows of the canvas. */
async function middle(canvas: HTMLCanvasElement): Promise<number[]> {
  const png = await page.screenshot({ element: canvas, save: false });
  const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
  const copy = new OffscreenCanvas(1, 1).getContext("2d")!;
  copy.drawImage(image, image.width / 2, image.height / 2, 1, 1, 0, 0, 1, 1);
  return Array.from(copy.getImageData(0, 0, 1, 1).data.subarray(0, 3));
}

describe("the Canvas", () => {
  it("draws again after the GPU device was lost", async () => {
    const { gpu, core, typefaces } = await makeRenderHarness();
    const editor = core.makeEditor();
    editor.load(scene("#ff0000"));
    const root = document.body.appendChild(document.createElement("div"));
    const shown = showCanvas(root, gpu, editor, typefaces, {
      edited: () => {},
      back: () => {},
      drawingIn: async () => undefined,
      export: {} as never,
      settings: new DrawingSettings(localStorage),
      appearance: new Appearance(localStorage, matchMedia("(prefers-color-scheme: dark)")),
    });
    const canvas = root.querySelector("canvas")!;
    await expect.poll(() => middle(canvas)).toEqual([255, 0, 0]);

    const restored = new Promise<void>((resolve) => gpu.onRestored(resolve));
    gpu.device.destroy();
    await restored;
    // The browser keeps showing the last frame: only a change tells that it draws.
    editor.load(scene("#0000ff"));
    shown.refresh();

    await expect.poll(() => middle(canvas)).toEqual([0, 0, 255]);
    shown.stop();
    root.remove();
  });
});

import type { Core, Geometry } from "../../core/Core";
import { CanvasRenderer } from "../rendering/CanvasRenderer";
import { offscreenFormat, renderOffscreen } from "../rendering/OffscreenFrame";
import type { RenderedImage } from "../rendering/RenderedImage";
import type { Typefaces } from "../text/Typeface";
import type { ThumbnailPainter } from "./Thumbnails";
import type { Gpu } from "../../WebGPUSupport";

/** Pixels. 4:3, like a Gallery card, and enough for a card of 260 points on a 2x screen; kept small because many thumbnails are held in memory. */
export const thumbnailWidth = 512;
export const thumbnailHeight = 384;
/** Paper kept free around the Scene, in pixels. */
export const thumbnailMargin = 16;

/**
 * Draws thumbnails of Drawings for the Gallery with the Canvas's own WebGPU
 * renderer, offscreen: the whole Scene, framed like "zoom to fit" (never
 * enlarged past 100 %), on the Canvas's paper, white or, in dark mode, dark.
 * A port of the Swift `ThumbnailRenderer`.
 *
 * One renderer is kept for all thumbnails, as making it is costly; it holds on
 * to no Drawing, which can be tens of megabytes. The Drawings are drawn one at
 * a time (`Thumbnails` sees to it).
 */
export class ThumbnailRenderer implements ThumbnailPainter {
  private renderer: CanvasRenderer | undefined;
  /** The device `renderer` was made on. */
  private device: GPUDevice | undefined;

  constructor(
    private readonly gpu: Gpu,
    private readonly core: Core,
    private readonly typefaces: Typefaces,
  ) {}

  /** `undefined` if `drawing` (a `.excalidraw` file's bytes) is no valid Drawing. */
  render(drawing: Uint8Array, dark = false): Promise<RenderedImage | undefined> {
    return this.gpu.use((device) => this.renderOn(device, drawing, dark));
  }

  private async renderOn(
    device: GPUDevice,
    drawing: Uint8Array,
    dark: boolean,
  ): Promise<RenderedImage | undefined> {
    if (this.device !== device) {
      this.renderer?.dispose();
      // No image is drawn larger than the thumbnail (only a cropped one's part shows coarser).
      this.renderer = new CanvasRenderer(
        device,
        offscreenFormat,
        this.typefaces,
        Math.max(thumbnailWidth, thumbnailHeight),
      );
      this.device = device;
    }
    const renderer = this.renderer!;
    const editor = this.core.makeEditor();
    let geometry: Geometry | undefined;
    try {
      editor.setDarkMode(dark);
      try {
        editor.load(drawing);
      } catch {
        return undefined;
      }
      // The core frames the Scene in a view as big as the thumbnail less its
      // margin; the margin is put back by moving the viewport.
      const margin = thumbnailMargin;
      editor.setViewSize(thumbnailWidth - 2 * margin, thumbnailHeight - 2 * margin);
      editor.zoomToFit();
      const { originX, originY, zoom } = editor.viewport();

      geometry = editor.geometry();
      renderer.files = editor;
      renderer.setGeometry(geometry);
      renderer.paperColor = editor.canvasColor();
      renderer.viewport = {
        originX: originX - margin / zoom,
        originY: originY - margin / zoom,
        zoom,
      };
      return await renderOffscreen(device, renderer, thumbnailWidth, thumbnailHeight, 1);
    } finally {
      renderer.clear();
      geometry?.free();
      editor.free();
    }
  }
}

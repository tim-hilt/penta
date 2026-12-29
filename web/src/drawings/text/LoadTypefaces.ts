import { Typefaces } from "./Typeface";
import { handDrawnFamily } from "./TextViewStyle";
import excalifontUrl from "../../../generated/Excalifont-Regular.ttf";
import interUrl from "../../../fonts/Inter.ttf";
import hackUrl from "../../../fonts/Hack-Regular.ttf";

/**
 * The typefaces of the Canvas, ready for the first frame: their files fetched
 * and read, and every family of the Text view loaded into the page.
 *
 * The files of Inter and Hack are the ones `fonts.css` gives the UI, fetched
 * by the same URL, so that the browser (offline: the precache) serves both
 * from one download. Excalifont is only used here: its bytes make the
 * "Excalifont" family, so that it works offline too.
 */
export async function loadTypefaces(): Promise<Typefaces> {
  const [handDrawn, normal, code] = await Promise.all(
    [excalifontUrl, interUrl, hackUrl].map(async (url) => {
      const response = await fetch(url);
      if (!response.ok) throw new Error(`no font ${url}: ${response.status}`);
      return new Uint8Array(await response.arrayBuffer());
    }),
  );
  const excalifont = new FontFace(handDrawnFamily, handDrawn.slice().buffer);
  document.fonts.add(await excalifont.load());
  // Declared by `fonts.css`; the Text view must not start in a fallback font.
  await Promise.all([document.fonts.load("16px Inter"), document.fonts.load("16px Hack")]);
  return new Typefaces({ handDrawn, normal, code });
}

import { startApp } from "./App";
import { registerServiceWorker } from "./offline/registerServiceWorker";
import { loadCore } from "./core/Core";
import { OpfsStorage } from "./storage/OpfsStorage";
import { Excalifont } from "./drawings/text/Excalifont";
import { loadExcalifontWebFont } from "./drawings/text/WebFont";
import { acquireDevice, showFailedPage, showUnsupportedPage } from "./WebGPUSupport";
import wasmUrl from "../generated/penta_web_bg.wasm";
import fontUrl from "../generated/Excalifont-Regular.ttf";

const root = document.getElementById("app")!;

async function main(): Promise<void> {
  const device = await acquireDevice(navigator.gpu);
  if (!device) return showUnsupportedPage(root);

  // The font is loaded before the first frame: text is measured and drawn with it.
  const response = await fetch(fontUrl);
  if (!response.ok) throw new Error(`no font: ${response.status}`);
  const fontBytes = new Uint8Array(await response.arrayBuffer());
  const font = new Excalifont(fontBytes);
  await loadExcalifontWebFont(fontBytes);
  const core = await loadCore(fetch(wasmUrl), font);
  await startApp(root, device, core, font, OpfsStorage.open());
}

registerServiceWorker();
main().catch((error) => {
  console.error(error);
  showFailedPage(root);
});

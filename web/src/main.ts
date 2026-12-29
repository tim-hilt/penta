import { startApp } from "./App";
import { registerServiceWorker } from "./offline/registerServiceWorker";
import { loadCore } from "./core/Core";
import { OpfsStorage } from "./storage/OpfsStorage";
import { loadTypefaces } from "./drawings/text/LoadTypefaces";
import { Gpu, showFailedPage, showUnsupportedPage } from "./WebGPUSupport";
import wasmUrl from "../generated/penta_web_bg.wasm";

const root = document.getElementById("app")!;

async function main(): Promise<void> {
  const gpu = await Gpu.acquire(navigator.gpu);
  if (!gpu) return showUnsupportedPage(root);

  // The fonts are loaded before the first frame: text is measured and drawn with them.
  const typefaces = await loadTypefaces();
  const core = await loadCore(fetch(wasmUrl), typefaces);
  await startApp(root, gpu, core, typefaces, OpfsStorage.open());
}

registerServiceWorker();
main().catch((error) => {
  console.error(error);
  showFailedPage(root);
});

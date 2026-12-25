/**
 * The GPU device the renderer needs (ADR-0015), or `undefined` where the
 * browser has no WebGPU or no adapter: there is no fallback renderer.
 */
export async function acquireDevice(gpu: GPU | undefined): Promise<GPUDevice | undefined> {
  if (!gpu) return undefined;
  try {
    const adapter = await gpu.requestAdapter();
    return adapter ? await adapter.requestDevice() : undefined;
  } catch {
    return undefined;
  }
}

/** Replaces the page with a note that the browser is not supported. */
export function showUnsupportedPage(root: HTMLElement): void {
  showNote(
    root,
    "This browser is not supported",
    "penta draws with WebGPU. Please use a recent Chrome, Edge, Safari (26 or newer) or Firefox (141 or newer, on Windows and macOS).",
  );
}

/** Replaces the page with a note that the app could not start, e.g. without storage or network. */
export function showFailedPage(root: HTMLElement): void {
  showNote(
    root,
    "penta could not start",
    "Please reload the page. In a private window the browser may not allow storing anything.",
  );
}

function showNote(root: HTMLElement, title: string, detail: string): void {
  root.replaceChildren();
  const page = document.createElement("main");
  page.className = "unsupported";
  const heading = document.createElement("h1");
  heading.textContent = title;
  const text = document.createElement("p");
  text.textContent = detail;
  page.append(heading, text);
  root.append(page);
}

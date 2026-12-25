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

/**
 * The GPU device in use. The browser may take it away (driver reset, memory
 * pressure); a new one is then acquired, and whoever holds GPU resources makes
 * them again (`onRestored`).
 */
export class Gpu {
  private readonly listeners = new Set<() => void>();
  private lost = false;
  /** Settles with the next device once this one is lost. */
  private next!: Promise<void>;

  private constructor(
    private readonly browser: GPU,
    private current: GPUDevice,
    private readonly retryDelay: number,
  ) {
    this.watch();
  }

  /**
   * `undefined` as for `acquireDevice`. `retryDelay` is the wait in milliseconds before a lost
   * device is replaced; it doubles with every try that finds none, up to half a minute.
   */
  static async acquire(browser: GPU | undefined, retryDelay = 100): Promise<Gpu | undefined> {
    const device = await acquireDevice(browser);
    return device && new Gpu(browser!, device, retryDelay);
  }

  get device(): GPUDevice {
    return this.current;
  }

  /** Calls `listener` after each new device. Returns a function that stops it. */
  onRestored(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  /**
   * `work` on the device, for what is made once and read back: done again on the new device if
   * the loss of the old one failed it.
   */
  async use<T>(work: (device: GPUDevice) => Promise<T>): Promise<T> {
    for (;;) {
      if (this.lost) await this.next;
      const device = this.current;
      try {
        return await work(device);
      } catch (error) {
        if (!(await isLost(device))) throw error;
        // The loss may be told after what failed because of it.
        if (device === this.current) await this.next;
      }
    }
  }

  private watch(): void {
    this.next = this.current.lost.then(async () => {
      this.lost = true;
      let device: GPUDevice | undefined;
      for (let delay = this.retryDelay; !device; delay = Math.min(delay * 2, 30_000)) {
        await new Promise((resolve) => setTimeout(resolve, delay));
        device = await acquireDevice(this.browser);
      }
      this.current = device;
      this.lost = false;
      this.watch();
      for (const listener of this.listeners) listener();
    });
  }
}

/** Whether `device` is lost, or is told to be within a moment. */
function isLost(device: GPUDevice): Promise<boolean> {
  return Promise.race([
    device.lost.then(() => true),
    new Promise<boolean>((resolve) => setTimeout(resolve, 100, false)),
  ]);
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

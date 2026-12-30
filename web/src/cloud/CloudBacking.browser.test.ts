import wasmUrl from "../../generated/penta_web_bg.wasm?url";
import { commands } from "vitest/browser";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { type Core, loadCore } from "../core/Core";
import { DrawingStore } from "../drawings/gallery/DrawingStore";
import { MemoryStorage } from "../storage/MemoryStorage";
import { CloudBacking, ConnectFailed } from "./CloudBacking";
import { MemoryTabGroup } from "./MemoryTabs";

// Connecting and Syncing against a real WebDAV server, `rclone serve webdav` allowing this page's
// origin, so that the browser's `fetch`, CORS and the protocol are all the real ones.

declare module "vitest/browser" {
  interface BrowserCommands {
    hasRclone(): Promise<boolean>;
    startWebDav(origin: string): Promise<string>;
    stopWebDav(): Promise<void>;
    readWebDavFile(path: string): Promise<string | null>;
    writeWebDavFile(path: string, text: string): Promise<void>;
    listWebDavFolder(path: string): Promise<string[]>;
  }
}

const hasRclone = await commands.hasRclone();
let core: Core;
let url: string;

beforeAll(async () => {
  if (!hasRclone) return;
  core = await loadCore(fetch(wasmUrl));
  url = await commands.startWebDav(location.origin);
});
afterAll(() => commands.stopWebDav());

const bytes = (text: string) => new TextEncoder().encode(text);
const drawing = `{"type":"excalidraw","version":2,"elements":[],"appState":{},"files":{}}`;

async function device() {
  const storage = new MemoryStorage();
  const store = new DrawingStore(storage, core);
  const cloud = await CloudBacking.open(
    core,
    storage,
    (input, init) => fetch(input, init),
    store,
    new MemoryTabGroup().tab(),
  );
  store.onLocalChange = () => cloud.localChange();
  return { store, cloud };
}

/** Long enough for a step that waits for the changes to stop. */
const patiently = { timeout: 15_000 };

describe.skipIf(!hasRclone)("a real WebDAV server", () => {
  it("refuses a wrong password and an address that is no server", async () => {
    const { cloud } = await device();
    await expect(cloud.connect(url, "user", "wrong")).rejects.toMatchObject({
      reason: "wrongCredentials",
    });
    await expect(cloud.connect(url.replace(/:\d+$/, ":1"), "user", "secret")).rejects.toThrow(
      ConnectFailed,
    );
    expect(cloud.connection).toBeUndefined();
  });

  it("connects, makes the folders and Syncs a Drawing both ways", async () => {
    const mine = await device();
    await mine.cloud.connect(url, "user", "secret");
    expect(await commands.listWebDavFolder("penta")).toContain("Drawings");

    await mine.store.save(bytes(drawing), "Up");
    await expect
      .poll(() => commands.readWebDavFile("penta/Drawings/Up.excalidraw"), patiently)
      .toBe(drawing);

    await commands.writeWebDavFile("penta/Drawings/Down.excalidraw", drawing);
    mine.cloud.setVisible(false);
    mine.cloud.setVisible(true);
    await expect
      .poll(async () => (await mine.store.list()).map((entry) => entry.name).sort(), patiently)
      .toEqual(["Down", "Up"]);

    await mine.cloud.disconnect();
  });
});

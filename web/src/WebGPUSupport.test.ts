import { describe, expect, it } from "vitest";
import { acquireDevice, Gpu } from "./WebGPUSupport";

const device = { label: "device" } as unknown as GPUDevice;
const adapter = { requestDevice: async () => device } as unknown as GPUAdapter;

describe("acquireDevice", () => {
  it("is unsupported without navigator.gpu", async () => {
    expect(await acquireDevice(undefined)).toBeUndefined();
  });

  it("is unsupported without an adapter", async () => {
    const gpu = { requestAdapter: async () => null } as unknown as GPU;
    expect(await acquireDevice(gpu)).toBeUndefined();
  });

  it("is unsupported when asking for the adapter fails", async () => {
    const gpu = {
      requestAdapter: async () => {
        throw new Error("blocked");
      },
    } as unknown as GPU;
    expect(await acquireDevice(gpu)).toBeUndefined();
  });

  it("gives the device of the adapter", async () => {
    const gpu = { requestAdapter: async () => adapter } as unknown as GPU;
    expect(await acquireDevice(gpu)).toBe(device);
  });
});

/** A device that can be lost, and a browser that hands out such devices; the adapter is missing `failures` times after a loss. */
function losable(failures = 0) {
  const devices: { device: GPUDevice; lose: () => void }[] = [];
  let missing = 0;
  const make = () => {
    let lose!: () => void;
    const lost = new Promise<void>((resolve) => (lose = resolve));
    const made = { lost } as unknown as GPUDevice;
    devices.push({
      device: made,
      lose: () => {
        missing = failures;
        lose();
      },
    });
    return made;
  };
  const gpu = {
    requestAdapter: async () => (missing-- > 0 ? null : { requestDevice: async () => make() }),
  } as unknown as GPU;
  return { gpu, devices };
}

describe("Gpu", () => {
  it("is unsupported without a device", async () => {
    expect(await Gpu.acquire(undefined)).toBeUndefined();
  });

  it("acquires a new device for a lost one, until there is one, and tells", async () => {
    const { gpu, devices } = losable(2);
    const held = (await Gpu.acquire(gpu, 1))!;
    const restored = new Promise<void>((resolve) => held.onRestored(resolve));
    expect(held.device).toBe(devices[0].device);

    devices[0].lose();
    await restored;

    expect(held.device).toBe(devices[1].device);
  });

  it("tells no listener that stopped listening", async () => {
    const { gpu, devices } = losable();
    const held = (await Gpu.acquire(gpu, 1))!;
    let told = 0;
    held.onRestored(() => told++)();
    const restored = new Promise<void>((resolve) => held.onRestored(resolve));

    devices[0].lose();
    await restored;

    expect(told).toBe(0);
  });

  it("does the work again that the loss of the device failed", async () => {
    const { gpu, devices } = losable();
    const held = (await Gpu.acquire(gpu, 1))!;

    const done = await held.use(async (device) => {
      if (device !== devices[0].device) return "drawn";
      devices[0].lose();
      throw new Error("lost");
    });

    expect(done).toBe("drawn");
  });

  it("passes on a failure that is not the device's", async () => {
    const held = (await Gpu.acquire(losable().gpu, 1))!;

    await expect(
      held.use(async () => {
        throw new Error("broken");
      }),
    ).rejects.toThrow("broken");
  });
});

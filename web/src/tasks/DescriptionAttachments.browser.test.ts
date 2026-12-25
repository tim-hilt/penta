import { describe, expect, it, vi } from "vitest";
import { DescriptionAttachments } from "./DescriptionAttachments";

describe("DescriptionAttachments", () => {
  it("frees the picture read after it was disposed of", async () => {
    let read!: (bytes: Uint8Array) => void;
    const attachments = new DescriptionAttachments({
      addAttachment: () => undefined,
      readAttachment: () => new Promise((resolve) => (read = resolve)),
    });
    const image = document.createElement("img");
    const created = vi.spyOn(URL, "createObjectURL");
    attachments.show(image, "a.png");
    attachments.dispose();
    read(new Uint8Array([1]));
    await new Promise((resolve) => setTimeout(resolve));
    expect(created).not.toHaveBeenCalled();
    expect(image.getAttribute("src")).toBeNull();
    created.mockRestore();
  });
});

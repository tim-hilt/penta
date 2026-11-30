/**
 * The text on the clipboard if the user allowed reading it already (a prompt on opening the
 * Command Menu would be in the way); empty if not, or if the browser can't say.
 */
export async function readClipboardIfAllowed(): Promise<string> {
  try {
    const allowed = await navigator.permissions.query({ name: "clipboard-read" as PermissionName });
    return allowed.state === "granted" ? await navigator.clipboard.readText() : "";
  } catch {
    return "";
  }
}

import { isApplePlatform } from "../drawings/input/KeyboardShortcuts";

/** Whether the Command Menu's shortcut is ⌘K (Apple platforms) rather than Ctrl-K. */
export const isMac = isApplePlatform(navigator.platform);

/** The shortcut that opens the Command Menu, as shown to the user. */
export const shortcutLabel = isMac ? "⌘K" : "Ctrl K";

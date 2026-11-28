# 06: Bottom bar and popover move above the keyboard

Spec: .scratch/phone-properties/spec.md
**ADRs:** ADR-0013

**Blocked by:** 05 (Action row triggers and popovers)

**Status:** done

**What to build:** While the hex code field of a colour popover is being edited on the phone, the Action row, the toolbar and the open popover move up together above the keyboard, so the field stays visible; they move back down when the keyboard closes. The popover's max height follows the space left above the Action row.

- [x] The phone bottom bar respects the keyboard's safe area; the popover stays anchored to its trigger
- [x] With the keyboard up in iPhone portrait the hex field is visible; in landscape the popover scrolls within the remaining height
- [x] Committing or dismissing the keyboard returns the layout to normal, with the popover still open
- [x] Checked on the iPhone simulator (portrait and landscape)

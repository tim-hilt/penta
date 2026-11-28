# 09: Phone layout: bottom toolbar, Action row and popovers

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0013

**Blocked by:** 08

**Status:** done

**What to build:** In a phone-sized window (width ≤ 599, or height < 500 with width < 1000) the Drawing shows the phone layout of the native app: the bottom toolbar, the Action row above it with the Properties panel split by concern into popovers and the Selection's actions. The layout switches live when the window is resized or the device is rotated.

- [x] Layout chosen by the same rule as Swift's `DrawingLayout`, via CSS media queries
- [x] Bottom toolbar and Action row ported from `MobileActionRow`/`ActionRowModel`; popovers ported from `PhonePopover`
- [x] Node tests ported from `ActionRowModelTests`
- [x] Checked by eye at phone widths with `make screenshot DEVICE=web` against the native iPhone screenshot

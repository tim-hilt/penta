# 01: Tracer: Dimensions while resizing one box Element

Spec: .scratch/dimensions/spec.md
**ADRs:** ADR-0006, ADR-0008, ADR-0010, ADR-0007

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** On the Mac, iPad and iPhone, the user turns on "Show dimensions". On the Mac it sits in the View menu. On iPad and iPhone it sits in the main menu under Settings. The choice is kept per Device and is off by default. While one box Element (rectangle, diamond, ellipse, image, text) is resized by a transform handle, subtle Dimensions show its width below and its height to the left. They sit outside the box, along its own rotated sides, as thin lines with end ticks and a small system-font label each.

The core owns the Dimensions setting and a Dimensions output. The output holds geometry for the lines and ticks, plus labels with their formatted text, anchor and angle. Clients draw the geometry with the overlay and the labels on top. Numbers have exactly two decimals, with the Unit fixed at one Scene pixel until ticket 05. Dimensions vanish instantly when the pointer lifts; the fade comes in ticket 02.

- [x] Core: the Editor has a Dimensions setting, off by default, set by the client only (never decided by the core, unlike Pencil-only drawing)
- [x] Core: while a transform-handle resize of one box Element runs with the setting on, the Dimensions output holds its unrotated width and height, formatted with two decimals ("240.00"); with no resize, or the setting off, there is none
- [x] Core: on a rotated Element, the lines and labels follow its rotated sides; labels carry the Element's angle
- [x] Core: lines, ticks and label anchors sit the same screen distance outside the box at any zoom, regenerated when the zoom changes as the overlay is (revision follows the overlay's)
- [x] Core: colours are the overlay's selection colour at reduced opacity, with dark-theme colours in Dark mode
- [x] Core: exports, the Scene geometry and the saved file never contain Dimensions
- [x] Rust tests through the Editor's public API with pointer sequences, as the existing transform tests do
- [x] The setting and the output are exported through UniFFI
- [x] Apple: the toggle sits in the Mac's View menu and in the main menu on iPad and iPhone, stored per Device and restored into each editor (as Pencil-only drawing is); a settings test with `IsolatedSettings`
- [x] Apple renderer: draws the Dimensions geometry over the overlay and the labels in the system font at a constant screen size, centred on their anchors and turned by their angle
- [x] Checked by eye with `make screenshot` on mac, ipad and iphone

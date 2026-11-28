# Web app

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0003, ADR-0006, ADR-0007, ADR-0008, ADR-0009, ADR-0010, ADR-0014, ADR-0015

## Problem Statement

The app exists only for Apple devices. On a Windows or Linux laptop, an Android phone or tablet, or any machine where the app cannot be installed (e.g. a managed work computer), the only option is excalidraw.com or the self-hosted `excalidraw/excalidraw` container on the Raspberry Pi. Both are the very thing this project exists to replace: on touch devices the context menu shows more often than is practical and Selections get lost when taps are not timed or placed just right. They also behave differently from the native app, so a user switching between devices has to switch between two sets of habits.

## Solution

A web app that is the same app as the native one, running in any recent browser with WebGPU. It behaves like the native app because it runs the same Rust core, compiled to WebAssembly, for everything platform-independent: the Scene, `.excalidraw` reading and writing, hit testing, the hand-drawn shape generator, Tools, Selection, gestures and undo. Its client is a close port of the Swift client: the same Gallery of Drawings, the same Canvas rendered the same way (on WebGPU instead of Metal), the same toolbar, Properties panel, Action row and Context menu, the same layouts for phone and wide screens, Dark mode and the Appearance setting.

Drawings are plain `.excalidraw` files kept in the browser's private storage for the site. A user can open an `.excalidraw` file from disk and download a Drawing as `.excalidraw` or PNG. The web app installs as a PWA and works fully offline once loaded.

It is served from a minimal static container on the Raspberry Pi that replaces the `excalidraw/excalidraw` container behind the existing Cloudflare tunnel, without changing the tunnel.

## User Stories

### Reaching the app

1. As a user on a device without the native app, I want to open the web app in my browser, so that I can draw anywhere.
2. As a user, I want the web app at the address the old self-hosted Excalidraw had, so that my bookmarks keep working.
3. As a user, I want the web app to load quickly, so that sketching an idea doesn't wait on a download.
4. As a user on a browser without WebGPU, I want a page that tells me my browser is not supported and which browsers are, so that I'm not left with a blank screen.
5. As a user, I want to install the web app to my home screen or desktop, so that it opens like an app, without browser chrome.
6. As a user without a network connection, I want the installed or previously loaded web app to open and work fully, so that I can draw offline.
7. As a user, I want the web app to pick up a new version on its own the next time I open it, so that I never have to clear caches.
8. As a user, I want my Drawings to stay when a new version of the web app is deployed, so that updates are safe.

### Gallery

9. As a user, I want to see all my Drawings in the Gallery with a thumbnail and name, so that I can find the one I want.
10. As a user, I want to create a new Drawing from the Gallery, named like the native app names new Drawings, so that I can start drawing right away.
11. As a user, I want to open a Drawing from the Gallery, so that I can continue working on it.
12. As a user, I want to rename, duplicate and delete Drawings in the Gallery, so that I can keep it tidy.
13. As a user, I want a rename to a name that is taken to get a distinct name, as in the native app, so that no Drawing is overwritten.
14. As a user, I want thumbnails to show the Drawing as it currently is, in the current Dark mode, so that the Gallery reflects my work.
15. As a user, I want to open an `.excalidraw` file from my computer's file system into the Gallery, so that I can bring in Drawings made elsewhere (excalidraw.com, the native app).
16. As a user, I want to drop an `.excalidraw` file onto the Gallery, so that importing is quick on a desktop.
17. As a user, I want an `.excalidraw` file that the app cannot read to be reported, not silently ignored, so that I know the import failed.
18. As a user, I want to go back from a Drawing to the Gallery, so that I can switch Drawings.

### Keeping my work

19. As a user, I want every change to be saved automatically, so that I never lose work.
20. As a user, I want a Drawing to reopen at the viewport I left it at, so that I can continue where I was.
21. As a user, I want the browser to keep my Drawings even when it is short on storage, so that it doesn't evict my work (the web app asks for persistent storage on the first save).
22. As a user, I want to download the open Drawing as an `.excalidraw` file, so that I can back it up or open it in excalidraw.com or the native app.
23. As a user, I want to download the open Drawing (or the Selection) as PNG, with or without background, as in the native app's Export PNG, so that I can share a picture of it.
24. As a user, I want Element types and properties the app does not understand to survive opening and saving, so that a Drawing from excalidraw.com loses nothing (ADR-0003).
25. As a user who clears the site's data in my browser, I understand that this removes the Drawings of that Device, so I download what I want to keep first.

### Drawing and editing

26. As a user, I want every Tool of the native app (selection, hand, rectangle, diamond, ellipse, line, arrow, freedraw, eraser, text, image and the rest the core offers), so that I can draw what I draw in the native app.
27. As a user, I want the Tool lock, so that I can draw several shapes of the same kind in a row.
28. As a user, I want shapes to look exactly like on excalidraw.com and in the native app, hand-drawn from the same seeds, so that a Drawing looks the same everywhere.
29. As a touch user, I want taps, drags, pans and pinches to behave exactly as in the native app, so that Selections are not lost to badly timed taps.
30. As a touch user, I want a pinch to zoom the Canvas and never the page, so that the toolbar and panels stay put.
31. As a touch user, I want no text-selection callout, magnifier, double-tap page zoom or overscroll bounce on the Canvas, so that the browser never gets in the way of drawing.
32. As a pen user, I want my pen's pressure to shape my freedraw Strokes, so that they look like ink.
33. As a finger or mouse user, I want simulated pressure on my Strokes, as in the native app, so that they look hand-drawn.
34. As a pen user, I want the native app's pen-only drawing setting, so that my palm or finger pans instead of drawing.
35. As a user, I want Box-select, Groups, Point handles, Binding, Labels and Erase to behave as in the native app, so that editing works the same everywhere.
36. As a user, I want to move, resize and turn the Selection with the transform handles, so that I can arrange my Drawing.
37. As a user, I want undo and redo, so that I can recover from mistakes.
38. As a user, I want to zoom in, zoom out, reset the zoom and zoom to fit, so that I can navigate large Drawings.
39. As a user, I want to insert an image from my file system and by pasting or dropping it, so that I can annotate pictures.

### Text

40. As a user, I want text in the hand-drawn Excalifont, sharp at any zoom, so that it looks like on excalidraw.com.
41. As a user, I want to type into the Text view at the position, size, zoom and style of the text, so that I see what I get while typing.
42. As a user, I want the system keyboard, autocorrect and dictation to work in the Text view, so that typing on a phone or tablet is comfortable.
43. As a user, I want to create a Label by double-tapping a shape (or Enter on a selected shape with a keyboard), so that I can name shapes.
44. As a user, I want a tap elsewhere to commit the text as one undo step, and empty text to vanish, as in the native app, so that text editing is predictable.
45. As a user, I want characters that Excalifont lacks to show as a visible placeholder box, so that I can tell something is there (proper fallback fonts come later).

### Properties panel and Action row

46. As a user on a wide screen, I want the Properties panel beside the Canvas, so that I can set stroke colour, background colour, fill style, stroke width, stroke style, sloppiness, edges, opacity, font size and text alignment.
47. As a user on a phone-sized window, I want the Action row with its popovers instead, so that the Canvas keeps most of the screen.
48. As a user, I want the layout to follow the window's size (resizing, split screen, rotation), at the same width the native app switches, so that the web app adapts like the native one.
49. As a user, I want the Properties panel to show the Selection's values (or none chosen where they are mixed), and set the style of the next Element when nothing is selected, as in the native app.

### Context menu and keyboard

50. As a touch user, I want a long-press with the selection Tool to open the Context menu, with cut, copy, paste, duplicate, group, ungroup, arrange and delete on an Element, and paste and select all on empty Canvas, so that I have these actions without a keyboard.
51. As a mouse user, I want a right-click to open the same Context menu, so that the web app works like a desktop app.
52. As a user, I want the browser's own context menu never to appear on the Canvas, so that it doesn't cover my Drawing.
53. As a user, I want paste from the Context menu to put the Elements where I opened it, so that pasting is precise.
54. As a keyboard user, I want the native app's keyboard shortcuts, with ⌘ on Apple devices and Ctrl elsewhere, so that I can work fast.
55. As a user, I want copy and paste of Elements to work between the web app, excalidraw.com and the native app, so that I can move content between them.
56. As a user, I want browser shortcuts the app uses (e.g. zoom, select all) to act on the Canvas, not on the page, so that they do what I expect.

### Appearance

57. As a user, I want Dark mode, with the Canvas looking like excalidraw.com's dark theme, so that the app isn't glaring at night.
58. As a user, I want the Appearance setting (System, Light, Dark) in Settings, kept per Device, so that I can choose independently of my OS.
59. As a user with Appearance on System, I want the web app to follow my OS's appearance live, so that it switches at sunset like my other apps.
60. As a user, I want Dark mode to never change my Drawing's file or a PNG export (ADR-0010), so that others see my Drawing as I made it.

### Accessibility

61. As a keyboard user, I want every toolbar button, panel control and menu item reachable by keyboard and labelled, so that I can use the chrome without a pointer.
62. As a screen reader user, I want the toolbar and panels labelled as in the native app, so that I know what each control does.

### Operator (self-hosting)

63. As the operator, I want to build the image on my Mac with one command and deploy it to the Raspberry Pi with another, so that releasing is quick.
64. As the operator, I want the image to be tiny and to run nothing but a static file server, so that it costs the Pi nothing.
65. As the operator, I want the new container to keep the compose service name `excalidraw` and listen on port 80, so that the Cloudflare tunnel needs no change.
66. As the operator, I want no reliance on Cloudflare features beyond the tunnel, so that I can move hosting easily.

### Developer

67. As a developer, I want `make check` to cover the web app's formatting, linting, wasm build and Node tests, so that one command still gates a commit.
68. As a developer, I want a dev server with the sample Drawing one URL flag away, so that I can see changes quickly.
69. As an agent, I want to validate the running web app through the Chrome DevTools MCP and `make screenshot DEVICE=web`, so that I can check layout and rendering by eye.
70. As a developer, I want the web client's modules to mirror the Swift client's, so that a change in one client is easy to carry over to the other.

## Implementation Decisions

### Architecture

- **Core unchanged in role** (ADR-0001, ADR-0006): the web app forwards raw pointer events (position, pointer type, pressure, timestamp) to the core's `Editor`, which owns Tools, Selection, gestures and undo, as for Swift. Core changes are made only where the web app needs a query Swift gets otherwise, and then for every client.
- **New crate beside the bindings** (ADR-0014): wraps the core with hand-written `wasm-bindgen` exports mirroring the UniFFI surface of the existing bindings crate: same names and shapes where the type system allows, so the TS client reads like the Swift one. It depends on the core only (not on the cloud crate; amended by ADR-0016, which adds the cloud crate without its `native` feature) and on nothing besides `wasm-bindgen`; no `js-sys`/`web-sys`.
  - Element geometry bypasses the bindings as typed-array views onto wasm memory, in the record format the Swift `GeometryBuffers` mirrors (ADR-0007). The TS mirror checks the record size like the Swift one does. Views are re-created after any call that may grow wasm memory.
  - The TextMeasurer port becomes an imported JS function backed by the TS Excalifont reader.
- **Rendering belongs to the client** (ADR-0008) and needs WebGPU, with no fallback (ADR-0015). The renderer is a file-by-file port of the Swift client's rendering modules to TS and WGSL, keeping names and structure: path flattening with zoom-derived tolerance, stroke segments with dashes, stencil-then-cover fill meshes, text line outlines, image textures and placeholders, the Canvas renderer with 4× MSAA, the offscreen frame, thumbnails and PNG export. Metal shaders become WGSL shaders with the same stages.
- **Text**: a small TTF reader in TS (cmap, glyf, hmtx, and kerning if Excalifont has it) replaces CoreText. It measures text for the core and supplies glyph outlines in the core's verb/coordinate format, cached per glyph, so text is drawn as filled paths like on Swift. Characters missing from Excalifont draw the font's missing-glyph outline. The TTF is served as is; no woff2 decoding. The Text view is a `<textarea>` styled in Excalifont and placed where the core's text editor description says.
- **Chrome in plain TS**, no UI framework: toolbar, Properties panel, Action row and its popovers, Context menu, Gallery, Settings, zoom controls. The core is the source of truth; after each event the chrome re-reads what it shows from the core and patches the DOM. Modules mirror their Swift counterparts (layout, action row model, colour palette, property groups, keyboard shortcuts, chrome colours).
- **Layout**: phone vs. desktop layout is decided from the container size by the same rule as Swift's layout module (phone when width ≤ 599, or height < 500 with width < 1000), applied as CSS media queries plus the same constants for margins and panel sizes.
- **Input**: Pointer Events only. The Canvas has `touch-action: none` and suppresses page zoom, double-tap zoom, the text-selection callout and overscroll. `pointerType` maps to the core's finger/pen/mouse, `pressure` is passed for pens. Long-press and secondary click with the selection Tool open the app's own Context menu (DOM) and the browser's menu is suppressed on the Canvas. Shortcuts come from the core's shortcut list; the primary modifier is ⌘ on Apple platforms and Ctrl elsewhere.
- **Clipboard**: the async Clipboard API with Excalidraw's clipboard format (plain-text JSON), as on Swift, so copy/paste works with excalidraw.com and the native app.
- **Appearance**: System / Light / Dark kept in the browser's local storage per Device; System follows `prefers-color-scheme` live. Dark mode is display only (ADR-0010), through the core's existing dark-mode setting and colour transform.

### Storage

- Drawings are plain `.excalidraw` files in the Origin Private File System, one file per Drawing as in the Documents folder (ADR-0003), with the same naming, rename, duplicate and delete rules as the Swift `DrawingStore`. Per-Drawing caches (thumbnail per appearance, last viewport) are kept beside them, like Swift's cache directory.
- The store's logic sits on a small storage interface with two implementations: OPFS, and in-memory for tests.
- Autosave on change, as on Swift. The first save requests persistent storage.
- Import: open-file picker and drag-and-drop of `.excalidraw` files into the Gallery. Export: downloads of `.excalidraw` (the stored file, exactly) and PNG (scope and background options as on Swift).
- No special handling per browser: OPFS everywhere, no File System Access directory picker.

### Glossary

- A browser profile on the web app's site is one **Device** (GLOSSARY.md). The product is "the web app", not "web client".

### Build and tooling

- The web app lives in its own top-level folder beside the Apple client. Bun is the package manager, bundler and dev server (HTML entry point, no Vite at runtime); Vitest runs tests; oxlint and oxfmt lint and format.
- The wasm is built with cargo for `wasm32-unknown-unknown` using its own release profile with `opt-level = "z"` (the native apps keep the current `release` profile), then `wasm-bindgen --target web` with the CLI pinned to the version in `Cargo.lock`. No `wasm-opt` for now.
- No hard size budget. Size is measured once the app works and optimised if it's too big.
- Make targets: build the wasm (rebuilt when the crates change), run the dev server, run the browser tests, deploy. `make check` gains, cheapest first: `oxfmt --check`, `oxlint`, the wasm build, `vitest run` (Node only).
- A `?sample` URL flag opens the sample Drawing in temporary storage, like `-UITestingOpenSampleDrawing`. `make screenshot DEVICE=web` builds, serves and captures it with Playwright's Chromium. AGENTS.md documents it and the Chrome DevTools MCP workflow.

### PWA and caching

- A web manifest and a service worker that precaches the hashed assets (JS, wasm, font, icons) and fetches `index.html` network-first, so the app works offline and picks up new deployments. No `Cache-Control` from the server and nothing set up in Cloudflare.

### Deployment

- A multi-stage Dockerfile:
  1. `rust:slim` with the wasm target and a prebuilt `wasm-bindgen` binary builds the wasm.
  2. `oven/bun` runs `bun install --frozen-lockfile` and the production build, following Bun's Docker guide but without its runtime stage.
  3. `lipanski/docker-static-website` (busybox httpd) serves the output on port 80, with an `httpd.conf` mapping `.wasm` to `application/wasm`.
- Stages 1 and 2 run on the build platform. Only the last stage targets `linux/arm64`.
- `make deploy-web` builds with `docker buildx --platform linux/arm64`, transfers with `docker save | ssh raspberry docker load`, and runs `docker compose up -d excalidraw` on the Pi. The compose service keeps the name `excalidraw` with the new image; the tunnel route `http://excalidraw:80` stays. The compose file is changed once by hand. No CI, no registry.

## Testing Decisions

- Good tests check behaviour you can observe through public interfaces: what the bindings return, the files the store writes, the segments and meshes the flatteners produce, the pictures the renderer draws. They don't check how those are computed. Written test-first (red, green, refactor).
- **Seam 1: the core `Editor`** (Rust integration tests, existing): only for core changes the web app forces, written test-first like the existing modules (e.g. `dark_mode.rs`, `text_editing.rs`, `geometry_cache.rs`).
- **Seam 2: the web client's modules in Vitest on Node, with the real wasm** (main seam, part of `make check`):
  - Bindings: load and save a Scene through the wasm `Editor` (unknown properties round-trip), send pointer events and see Elements created, read geometry back through the typed-array views with the right record size, text measured through the imported measurer. Prior art: `CoreBindingsTests`.
  - Pure client modules, ported from their Swift twins together with their tests: Excalifont reader (advances and outlines read from the real TTF; prior art `ExcalifontTests`), path flattener, stroke flattener with dashes (`StrokeFlattenerTests`), fill mesh (`FillMeshTests`), geometry buffers (`GeometryBuffersTests`), keyboard shortcuts with ⌘/Ctrl (`KeyboardShortcutsTests`), layout (`DrawingLayoutTests`), action row model (`ActionRowModelTests`), colour palette (`ColorPaletteTests`), appearance (`AppearanceTests`).
  - Drawing store and Gallery logic against the in-memory storage: naming of new Drawings, distinct names on rename and duplicate, delete removes caches, autosave writes, import of valid and invalid files. Prior art: `DrawingStoreTests`, `GalleryTests`, `AutosaveTests`.
- **Seam 3: the browser, in Vitest browser mode with Playwright's Chromium and WebGPU** (own make target, outside `make check`):
  - Renderer reference images: the production Canvas renderer draws hand-built geometry and test scenes offscreen, compared with PNGs kept in the web app's folder (not shared with Swift: Metal and WebGPU anti-aliasing differ), with the Swift tolerance (8/255 per channel, 0.02 % of pixels). Prior art: `CanvasReferenceTests`, `FillRenderingTests`, `TextRenderingTests`, `ImageRenderingTests`, `docs/renderer-reference-images.md`.
  - The OPFS storage: files written as plain `.excalidraw`, readable after a reload.
  - Thumbnails per appearance and PNG export, including that an export in Dark mode matches the light one. Prior art: `ThumbnailRendererTests`, `PNGExportTests`.
- **By eye**: `make screenshot DEVICE=web` and the Chrome DevTools MCP on `?sample`, at phone and desktop widths, in light and dark, compared with excalidraw.com and the native app's screenshots.
- No end-to-end tests driving the whole app with pointer events: interaction is owned and tested in the core (ADR-0006).

## Out of Scope

- Excalidraw's library, sharing via links and live collaboration.
- Importing the old `excalidraw/excalidraw` container's scene from the site's local storage; the web app starts empty.
- Fallback fonts for characters Excalifont lacks (CJK, emoji): a later issue.
- A Canvas2D or WebGL renderer for browsers without WebGPU.
- Choosing a folder on disk for the Drawings (File System Access API) or any other per-browser storage.
- Server-side rendering, any server logic, accounts.
- A size budget enforced by `make check`, and `wasm-opt`.
- CI, image registries, Cloudflare configuration beyond the existing tunnel.
- Apple Pencil-only features with no web equivalent (Pencil double-tap, Scribble outside the Text view).

## Further Notes

- The tunnel token in the Pi's `docker-compose.yml` is in plain text; consider rotating it and moving it to an env file while editing that file for the deployment.
- WebGPU, service workers and OPFS need a secure context: `localhost` in development, the Cloudflare hostname in production. Testing on a phone or tablet on the LAN needs the deployed site or an https tunnel.
- Pen-only drawing on the web uses `pointerType == "pen"`; whether it is offered on every device or only where a pen has been seen follows the native app's rule.
- The UniFFI surface is now mirrored twice (ADR-0014): a change to the bindings that the web app needs is made in both crates.

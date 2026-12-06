# Files leaving the app are Image Files; the app and the cloud keep `.excalidraw`

Builds on ADR-0003, ADR-0011 and ADR-0040.

Every file that leaves the app is an Image File. That covers Export, Save As, Save a Copy and the Gallery's share. An Image File is a PNG of the Drawing with the Elements it shows embedded, named `.excalidraw.png` and laid out the way excalidraw.com lays it out: a `tEXt` chunk named `application/vnd.excalidraw+json` holding zlib-compressed JSON. A file in a project folder can then be viewed in any image viewer, in a git host or a README, and opened as a Drawing in the app, on excalidraw.com and in VS Code. Inside the app, Drawings are still stored as plain `.excalidraw` files, and so are the copies in Cloud Backing. Open and Import accept both kinds of file, and a Disk File keeps the kind of file it was Opened as.

## Considered Options

- **Image Files in the app and the cloud too**: a picture would be drawn on every autosave of every Drawing, every Sync merge would have to unpack the PNG, and uploads would get bigger.
- **Turning existing `.excalidraw` Disk Files into Image Files**: the app would rename files in the user's project.
- **Writing the Drawing into the PNG uncompressed, or compressing it in the core**: uncompressed files with embedded pictures get large, and a deflate written in the core is code that both platforms already ship (the Compression framework on Apple, `CompressionStream` in the browser). So the core only reads and writes the PNG chunk, and each client compresses and decompresses.
- **A suffix of our own (e.g. `.penta.png`)**: VS Code's Excalidraw extension would only see a picture. Only the domain term is our own (Image File), so the suffix can change later without changing the term.

## Consequences

- A Disk File gets a new picture whenever its Scene changes, including after an outside edit is merged in. Comparing two files compares only the embedded Elements, never the pixels.
- The picture is always light mode at 2x, on white paper, as Export draws it (ADR-0010). An empty Drawing gets a small blank white picture.
- The system knows a file's type only by its last extension, so on Apple penta is registered as an editor (never the default) for every PNG. A PNG with no Drawing in it is refused when Opened or Imported.
- A PNG with a Drawing in it that is pasted or dropped onto the Canvas brings in its Elements, not a picture.
- If a platform or app removes the `tEXt` chunk (some clipboards, saving to Photos), only the picture is left.

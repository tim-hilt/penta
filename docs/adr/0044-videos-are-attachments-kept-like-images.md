# Videos are Attachments kept like Images; HEIC is stored as JPEG

Amends ADR-0029.

A Video is kept the same way as an Image: as `<random-id>.<ext>` beside its Task or Note, and referenced inline as `![](<id>.<ext>)`. The two together are Attachments, which share one set of rules for Sync, Close and release. MP4 and MOV are kept byte for byte and never transcoded. Other video formats are refused. There is no size limit. HEIC, the iPhone's photo format, is now stored as high-quality JPEG rather than PNG. PNG is several times larger, and the web app and Obsidian on other platforms can't show HEIC. PNG remains the fallback for every other format.

## Considered Options

- **A separate `attachments:` list in the front matter**: shows a strip of thumbnails, but adds a second storage model with its own merge and delete rules. Obsidian would not show the files.
- **Transcoding Videos to a smaller size**: saves storage and Sync time, but adds encoder work and quality loss to every client. Attachments are never downscaled (ADR-0029).
- **Keeping HEIC as is**: smallest file, but unreadable outside Apple platforms.

## Consequences

- One large Video can make every Sync slower on each Device until it has transferred.
- The CLI only reads Attachments (via absolute paths). Adding one from the CLI is ruled out.

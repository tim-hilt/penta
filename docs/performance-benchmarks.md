# Performance benchmarks

The spec's performance targets are measured, not blocking. This page lists the
Benchmark Scenes, how to measure each target, and the latest results.

## Benchmark Scenes

`benchmarks/scene-1000.excalidraw` and `benchmarks/scene-5000.excalidraw` are
1,000 and 5,000 Elements on a 100-column grid, cycling rectangle, ellipse,
diamond, line, arrow, freedraw (24 points) and text, with hachure,
cross-hatch and solid fills and both roughness 0 and 1. They're generated
deterministically; regenerate them with `node benchmarks/generate.mjs` (Node is
needed only for this, not for `cargo test`).

`cargo test` checks that both Scenes load with their Element counts
(the `benchmarks` tests in `crates/drawing/src/lib.rs`).

`make bench` also generates 1,000 Task files itself (100 Parents with three
Subtasks each, some Blocked by, three Filters; `crates/tasks/src/store/benchmarks.rs`).
No fixture is committed.

## Procedure

Run everything from the repo root, on a Release build.

| Target | How to measure |
| --- | --- |
| Open 1,000 Elements < 200 ms | `make bench`: loads `scene-1000` and builds its geometry through the `Editor`, best of 10. This is the core's share. For the end-to-end time on a device, open the Scene from the Gallery while recording with Instruments' *Time Profiler* and measure from the tap to the first Canvas frame. |
| Tasks screen over 1,000 Tasks (no target yet) | `make bench`: after editing one Task, times the Filters with counts, the first Filter's Groups and the Subtasks of every row that has some, on disk, best of 5. |
| Command Menu query < 100 ms over 2,000 Tasks, 2,000 Notes, 500 Bookmarks | `make bench`: a query that scans every text, on disk, best of 5. Last run (2026-12-25): 69 ms on the MacBook Air M1; 241 ms before Notes and Bookmarks kept what they had read (`FolderCache`) and the matching skipped the letters that can't start a match. |
| Reading Books (no target yet) | `make bench`: a generated EPUB (200 DEFLATEd chapters, 3.4 MB of text; `crates/books/src/benchmarks.rs`): open, the text of every chapter, and a Book Search for a whole word, each best of 5; a Library of 500 EPUBs opened and listed; a WebDAV listing of 5,000 files (`crates/cloud/src/benchmarks.rs`). The baseline for replacing inflate, XML and Unicode code (`.scratch/zero-dependencies`). |
| Download < 10 MB | `make ipa`, then check the size of `apple/build/penta.ipa` (an unsigned iOS Release build, zipped). App Store thinning only makes it smaller. |
| < 150 MB memory at 5,000 Elements | Paste the JSON of `scene-5000` into a new Drawing on the device, then pan, zoom and draw for 30 s while recording with Instruments' *Allocations* (or Xcode's memory gauge). Record the peak *Persistent* footprint. As a quick core-only check, run `/usr/bin/time -l` on the release `benchmarks` test binary and read *maximum resident set size*. |
| 120 fps pan/zoom/draw at 5,000 Elements | On iPhone 15 Pro and iPad Pro 4th gen (both ProMotion), paste the JSON of `scene-5000` into a new Drawing, then pan, pinch-zoom and draw freedraw strokes for 30 s each while recording with Instruments' *Animation Hitches* template. Target: frame time ≤ 8.3 ms and no hitches. Simulators don't count. `make bench` also measures the core's share of one input event in `scene-5000` (a pinch step with one Element selected, and a mouse box-select step that grows the Selection to thousands of Elements), including the queries the client makes after each event; it fails above 8.3 ms. `make bench` runs every Context's benchmarks and fails at the end if any missed. |
| No work while idle | Open a Drawing in a Release build and watch the process for 10 s with nothing touched: `top -pid <pid> -stats cpu,idlew` shows 0 % CPU and 0 idle wake-ups (no render loop). `CanvasViewTests` checks the same on frame counts. |

## Results

Recorded 2026-11-03 on a MacBook Air M1 (core and size), rechecked
2026-11-05 in review R14 (open: 4.9 ms; `.ipa`: 1.2 MB, 3.8 MB `.app`) and
review R15 (input events, Mac app memory and idle). The device runs haven't
been recorded yet, as they need the physical devices and Instruments.

R15 on the Mac, Release build, `scene-5000` opened in a 900×450 pt window
(Retina): footprint (`footprint <pid>`) 110 MB, of which ~37 MB are the
Canvas's GPU buffers; 0.0 % CPU and 0 idle wake-ups while idle. Before R15 the
same was 135–148 MB: the 4× multisampled colour and the stencil buffer were
kept in memory (20 bytes per device pixel, ~110 MB for a full-screen iPad
Pro); they now live only in tile memory (`CanvasRenderer`, memoryless). A
box-select step that selects most of `scene-5000` took 34 ms in the core before
R15 (`Selection::contains` was a linear search, called per Element), 4.4 ms
after.

| Target | Result | Status |
| --- | --- | --- |
| Open 1,000 Elements < 200 ms | 4.4 ms (core: load + geometry, best of 10) | met (core); end-to-end on device not yet measured |
| Tasks screen over 1,000 Tasks | 70 ms (core, best of 5, MacBook Air M1, 2026-12-25; 154 ms before a folder was listed with its files' stamps in one go (`getattrlistbulk`), 198 ms before the store kept what it makes of the files, 1.74 s before the store kept the Task files it had read, ticket `lighter-lists/02`) | baseline |
| Reading Books (no target yet) | 2026-12-29, MacBook Air M1, core, best of 5 (`miniz_oxide`, `quick-xml`, `unicode-normalization`): open a 0.9 MB EPUB 0.23 ms; text of its 200 chapters (3.4 MB) 25 ms; Book Search for a whole word (18,811 matches) 62 ms; Library of 500 EPUBs opened and listed 17 ms; WebDAV listing of 5,000 files (1.6 MB) 11 ms. With our own inflate and XML (`zero-dependencies` 06-08), on an EPUB now compressed with fixed codes only: open 0.23 ms; text 28.2-28.7 ms (25.1-25.7 ms on the old EPUB); Book Search 65 ms; Library 16.5 ms; WebDAV listing 7.6 ms | baseline |
| Download < 10 MB | 4.0 MB `.ipa`, 7.0 MB executable (4.5 and 7.9 MB before a panic aborted and Tasks, Notes, Bookmarks and the Command Menu were built for size, 8.2 MB before the bindings, the CLI and Sync were built for size), iOS Release, 2026-12-25; 8.6 MB (26 MB) before symbols were stripped and the bindings made internal | met |
| Web app's first download (no target yet) | 0.86 MB, 2026-12-25: `web/dist` has a `.gz` beside what BusyBox can send compressed (2.4 MB before) | baseline |
| A Drawing with 26 MB of images (no target yet) | core, MacBook Air M1, 2026-12-25: load 13 ms, save 12 ms, reading its Item ID 4 ms (44, 35 and 22 ms before strings were scanned in blocks and the ID read without keeping the rest) | baseline |
| Sync memory (no target yet) | A few files at a time, whatever a step transfers (`crates/cloud/tests/sync_memory.rs`); every uploaded file until the step ended before 2026-12-25. Web: 3 downloads and 5 uploads of 20 MB leave the wasm memory at 41 MB (162 MB before) | baseline |
| < 150 MB memory at 5,000 Elements | 35 MB peak RSS (core only, both Scenes loaded with geometry); 110 MB footprint of the Mac app with `scene-5000` open | met (core, Mac); app on device not yet measured |
| 120 fps pan/zoom/draw at 5,000 Elements | core's share of an input event: pinch step 2.2 ms, box-select step 4.4 ms (`make bench`); `geometry()` after a one-Element change 0.9 ms mean, 1.4 ms slowest (was 8.8 ms before the per-Element cache, issue 56) and, with all 5,000 selected, a move step 3.6 ms, a resize step 6 ms and a rotate step 5 ms, their first step (setting the gesture up) 7, 14 and 11 ms, undo 6-8 ms (issue 63) | pending device run; known misses filed. Since the align/distribute fix (2026-12-23, `reliable-tests/03`): box-select step 4.6 ms, move 4.2 ms, resize 6.7 ms, rotate 5.7 ms (steady steps; was 22-36 ms, the Properties panel built every unit of the Selection just to count them) |
| No work while idle | 0.0 % CPU, 0 idle wake-ups (Mac, `scene-5000` open) | met |

The first step of a resize or rotate of a large Selection (which keeps what
each Element was, for the gesture and its undo) still takes more than a frame,
and `geometry()` regenerates every moved Element at each step (issue 56 caches
only unchanged ones). File a ticket under `.scratch/` for any other target a later run
misses.

## Release sizes

`make sizes` builds what ships as the releases do and prints these, in bytes (ADR-0048). Every ticket of `.scratch/zero-dependencies` reports the same numbers.

Baseline, 2026-12-29 (88c90108, MacBook Air M1, 141 external crates in `Cargo.lock`):

| What | Raw | Gzipped |
| --- | --- | --- |
| Mac executable | 6,930,232 | |
| Mac Share extension | 1,045,032 | |
| iOS executable | 6,905,440 | |
| iOS Share extension | 1,042,064 | |
| iOS `.ipa` | 4,120,342 | |
| Web `.wasm` | 1,760,257 | 600,982 |
| Web JavaScript (`chunk-*.js`) | 396,928 | 105,160 |

After `ureq` and its TLS went (`zero-dependencies` 14, 2026-12-30, 86 external crates in `Cargo.lock`, all of them `uniffi`'s and `wasm-bindgen`'s): `make bench` unchanged.

| What | Raw | Gzipped |
| --- | --- | --- |
| Mac executable | 6,530,936 | |
| Mac Share extension | 1,061,944 | |
| iOS executable | 6,508,656 | |
| iOS Share extension | 1,075,296 | |
| iOS `.ipa` | 3,892,500 | |
| Web `.wasm` | 1,671,785 | 548,963 |
| Web JavaScript (`chunk-*.js`) | 396,928 | 105,155 |

`make web-bindings-bench` (`zero-dependencies` 30, 2026-12-30, Node 26 on the MacBook Air M1): the web backend of the bindings generator over `wasm-bindgen` on the same functions in one wasm module. Ratios of ours over theirs: scalar calls 1.00, enum calls 0.70, records of numbers 0.62, short strings 0.90, 10 MB ASCII 1.01, 3M non-ASCII characters 1.00, 200,000 records with text 0.31. It went with `wasm-bindgen` (`zero-dependencies` 39), as did its `make` target.

After `wasm-bindgen` went (`zero-dependencies` 39, 2026-12-30, no external crates in `Cargo.lock`): the web `.wasm` is 1,692,998 bytes raw and 576,277 gzipped, the JavaScript (`chunk-*.js`) 350,015 and 100,199.

Zero (`zero-dependencies` 40, 2026-12-30, MacBook Air M1, no external crates in `Cargo.lock`), against the baseline above:

| What | Raw | Gzipped |
| --- | --- | --- |
| Mac executable | 6,328,744 | |
| Mac Share extension | 1,111,064 | |
| iOS executable | 6,307,776 | |
| iOS Share extension | 1,107,664 | |
| iOS `.ipa` | 3,806,722 | |
| Web `.wasm` | 1,692,998 | 576,277 |
| Web JavaScript (`chunk-*.js`) | 350,015 | 100,199 |

The Mac executable is 602,000 bytes (8.7%) under the baseline, the `.ipa` 313,000 (7.6%), the web JavaScript 47,000 (11.8%); the `.wasm` is 67,000 (3.8%) smaller, the gzipped one 25,000 (4.1%) smaller. The Share extensions are 6-7% larger (the generated bindings' runtime). A clean release build of `penta-bindings` and `penta-web` takes 17 s, 32 s at the baseline. `make bench`: Tasks screen 68 ms, Command Menu query 77 ms, open a 1.4 MB EPUB 0.22 ms, text of its chapters 27.8 ms, Book Search 66 ms, Library of 500 EPUBs 16.2 ms, WebDAV listing 8.1 ms (miniz_oxide, quick-xml and unicode-normalization at the baseline: 0.23, 25, 62, 17 and 11 ms; the EPUB is compressed with fixed codes only since ticket 08, so the text and search times differ from the old one's by noise and that).

After Hack lost its hinting and glyph names (`docs/fonts.md`, 2026-12-30): the `.ipa` is 3,749,528 bytes (57,000 less), Hack on the web 86,066 gzipped (147,664 before), the `.wasm` 1,698,362 and 578,334 gzipped, the JavaScript 351,411 and 100,548. Merging two versions of a 10,000-line Note edited at both ends takes 6 MB (403 MB before) and 0.7 s on the MacBook Air M1.

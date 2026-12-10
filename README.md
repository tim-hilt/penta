<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-dark-transparent.png">
    <img src="docs/brand/logo-light-transparent.png" alt="Penta logo" width="160">
  </picture>
</p>

# Penta

Penta is Greek for 5: one app for five concerns — **tasks**, **notes**, **bookmarks**, **drawings** and **books**.

## Architecture

- **Rust core** (`crates/`): one crate per concern over a shared `base`, plus `search`, `command-menu` and `cloud` (sync). See `docs/adr/`.
- **Apple app** (`apple/`): SwiftUI for macOS, iOS and iPadOS, bound to the core through UniFFI (`crates/bindings`).
- **Web app** (`web/`): TypeScript on WebGPU, bound to the core as wasm (`crates/web`).
- Data lives as plain files (Markdown, `.excalidraw`) that sync between devices.

Domain terms: `GLOSSARY-MAP.md`.

## Build

Requires Rust, Xcode and [Bun](https://bun.sh).

```sh
make build      # Apple app (macOS + iOS simulator)
make web-dev    # web dev server
make check      # lint and tests; run before committing
make test-ui    # Apple UI tests
```

## Install the CLI

- **Mac:** Settings → Install Command Line Tool links the app's executable as `penta` into `~/.local/bin` (or `~/bin`, Homebrew's or `/usr/local/bin`), so `penta` works in any terminal and uses the app's Tasks.
- **Linux, headless:** `make cli-archives` builds `target/archives/penta-<target>.tar.gz`; unpack `penta` onto your `PATH`. Its data lives in `$XDG_DATA_HOME/penta`.

See `Makefile` for more targets (`ipa`, `run`, `screenshot`, `bench`).

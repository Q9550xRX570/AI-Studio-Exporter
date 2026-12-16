# AI Studio Exporter

Native, 100% offline cross-platform viewer and multi-format exporter for extensionless Google AI Studio JSON backups, built with **Rust** (`exporter-core`), **SQLite (WAL + FTS5 + Zstd)**, embedded **Typst** vector PDF rendering, and **Tauri v2 + Svelte 5 (Runes)** for **Android, Linux, Windows, and macOS**.

## Features

- **1:1 Interface Modes**: Switch persistently between **Google Antigravity** and **Google AI Studio (Dark & Light)** interfaces, driven by single-source-of-truth CSS token files and bundled offline fonts/icons.
- **Extensionless Backup Importer**: Directly imports extensionless Google AI Studio JSON files, recursive folders, and Google Drive / Takeout `.zip` archives with SHA-256 deduplication.
- **8 Export Formats (Single & Batch / ZIP)**: `.html` (1:1 offline themed), `.pdf` (pure Rust embedded Typst vector engine), `.md`, `.txt`, `.json` (normalized or lossless raw), `.docx`, `.jsonl`, `.csv`.
- **Smooth 500+ Turn Performance**: Paginated Rust-to-WebView IPC, Rust-side Markdown/Syntect rendering, dynamic-height Virtual Scroll, SQLite FTS5 cross-conversation search, and AI Studio Turn Rail.
- **Local Privacy**: Zero telemetry, strict `connect-src 'none'` CSP, no remote fonts or scripts.

## Workspace Layout

- `crates/exporter-core` — Pure Rust parser, SQLite FTS5 library, single-source view-model mapper, and 8-format exporter engine.
- `crates/exporter-cli` — Standalone native CLI for converting backups from the terminal.
- `src-tauri` — Tauri v2 desktop & Android mobile host with paginated streaming IPC commands.
- `ui` — Thin Svelte 5 + TypeScript + token CSS interface with bundled OFL/Apache fonts.

## Development & Verification

```bash
# Run Rust core unit, 8-format, and 500-turn benchmark tests
cargo test -p exporter-core --release -- --nocapture

# Verify token discipline, offline compliance, and zero private screenshot strings
node scripts/verify-tokens-and-privacy.mjs

# Build UI & run cross-engine Playwright tests (Chromium, Firefox, WebKit)
npm --prefix ui run build
npm --prefix ui run test:e2e

# Build native desktop binary
cargo build --release --workspace
```

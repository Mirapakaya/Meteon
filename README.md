# Meteon 4.0 (Android, Rust)

A private, offline-first workspace for notes, databases, tasks, journals, flashcards, and canvases — built in **Rust** with **Tessera 4.0** for Android (`org.phireox.meteon`).

- Plain Markdown files stored locally on device (no account, no cloud, no telemetry).
- Optional assistant (off by default, requires your own API key and explicit consent before sending notes).
- Legacy repository (read-only): [Mirapakaya/Meteon-3.0.0](https://github.com/Mirapakaya/Meteon-3.0.0).

## Download

Latest alpha build (`debug-signed-alpha` until production signing secrets are added to repository Actions secrets):

- Release: [v4.0.0-alpha.2](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.2)
- APK: `Meteon_4.0.0-alpha.2_arm64.apk` (`17,473,101` bytes)
- SHA-256: `ec054a396304f72f8ae7b0b08f6c2cd084e8f0cab58acd72b8518af1193067da`
- CI run: [52053086354](https://github.com/Mirapakaya/Meteon/actions/runs/52053086354) (`Rust checks & tests`, `Android APK (arm64)`, and `Emulator Verification (x86_64)` passed on API 35 + `lavapipe`)

## Screenshots (Android Emulator, API 35)

Captured from the pure Rust + Tessera 4.0 Android build using vendored Lucide SVG icons and bundled OFL fonts (`Inter`, `Source Serif 4`, `JetBrains Mono`). Onboarding and empty Home come from a clean fresh install; populated Home, page editor, and block menu use the debug-only `.meteon/seed-debug` flag.

| Create Profile (Fresh) | Use Case (Fresh) | Tips (Fresh) |
|---|---|---|
| ![Create Profile](docs/visual/s02-create-profile.png) | ![Use Case](docs/visual/s03-use-case.png) | ![Tips](docs/visual/s04-tips.png) |

| Home Empty (Fresh) | Home (Light) | Home (Dark) |
|---|---|---|
| ![Home Empty](docs/visual/s06-home-clean.png) | ![Home Light](docs/visual/s06-home-light.png) | ![Home Dark](docs/visual/s06-home-dark.png) |

| New Menu | Workspace Menu | Search |
|---|---|---|
| ![New Menu](docs/visual/s07-new-menu.png) | ![Workspace Menu](docs/visual/s08-workspace-menu.png) | ![Search](docs/visual/s09-search.png) |

| Search Filters | Page Editor | Block Menu |
|---|---|---|
| ![Search Filters](docs/visual/s10-search-filters.png) | ![Page Editor](docs/visual/s11-page.png) | ![Block Menu](docs/visual/s13-block-menu.png) |

| Page Actions (OFL Fonts) | Assistant (Off by Default) | Inbox |
|---|---|---|
| ![Page Actions](docs/visual/s20-page-actions.png) | ![Assistant](docs/visual/s40-assistant.png) | ![Inbox](docs/visual/s43-inbox.png) |

| Settings (Light) | Settings (Dark) |
|---|---|
| ![Settings Light](docs/visual/s44-settings-light.png) | ![Settings Dark](docs/visual/s44-settings-dark.png) |

## Architecture

- `crates/meteon-core/` — document model, rich text, command layer, block editor, databases, tasks, calendar, journal, canvas, mind map, graph, flashcards, search, encryption, incremental Markdown + lossless JSON persistence.
- `src/save_worker.rs` — debounced (500 ms) background save queue with atomic flush and error reporting.
- `src/design/` — linear sRGB light/dark tokens, typography scale, motion curves, embedded Lucide SVGs (`assets/icons/`), Meteon mark (`assets/brand/meteon-mark.svg`).
- `src/components/` — custom `#[tessera]` component kit (zero Material 3 widget appearances).
- `src/screens/` — onboarding, home, search, page & sheets, databases, assistant, inbox, settings, tools.
- `src/platform/android.rs` — safe JNI helpers (`with_local_frame`, exception clearing, cached `getFilesDir`, `uiMode`, `fontScale`).

## Current Status

- Phase 1 (Bugs 1–14, command layer, undo history, incremental saves, Trash safety, onboarding on fresh vaults) is **Tested** (50/50 workspace tests passing) and core flows are **Verified on emulator** (API 35, zero crashes).
- See [docs/STATUS.md](docs/STATUS.md) and [docs/BACKLOG.md](docs/BACKLOG.md) for exact verification status, open gaps, and physical-device items.

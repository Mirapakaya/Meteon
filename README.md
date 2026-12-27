# Meteon 4.0 (Android, Rust)

A private, offline-first workspace for notes, databases, tasks, journals, flashcards, and canvases — built in **Rust** with **Tessera 4.0** for Android (`org.phireox.meteon`).

- Plain Markdown files stored locally on device (no account, no cloud, no telemetry).
- Optional assistant (off by default, requires your own API key and explicit consent before sending notes).
- Legacy repository (read-only): [Mirapakaya/Meteon-3.0.0](https://github.com/Mirapakaya/Meteon-3.0.0).

## Download

Latest alpha build (`debug-signed-alpha` until production signing secrets are added to repository Actions secrets):

- Release: [v4.0.0-alpha.4](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.4)
- APK: `Meteon_4.0.0-alpha.4_arm64.apk` (`17,993,293` bytes)
- SHA-256: `bb4a0d54666e73d2db08c64c78becbcc9b0ada50decd472c7322ddae4f4b75ae`
- CI run: [52067047074](https://github.com/Mirapakaya/Meteon/actions/runs/52067047074) (`Rust checks & tests`, `Android APK (arm64)`, and `Emulator Verification (x86_64)` passed on API 35 + `lavapipe`)

## Screenshots (Android Emulator, API 35)

Captured from the pure Rust + Tessera 4.0 Android build using vendored Lucide SVG icons and bundled OFL fonts (`Inter`, `Source Serif 4`, `JetBrains Mono`). Onboarding, empty Home, fresh page typing (`FreshNote`), Trash, Restore, force-stop persistence, format/color, block actions, and page actions come from a clean fresh install; populated Home, Search, Inbox, and block menu use the debug-only `.meteon/seed-debug` flag.

| Create Profile (Light) | Create Profile (Dark) | Home Empty (Fresh) |
|---|---|---|
| ![Create Profile](docs/visual/s02-create-profile.png) | ![Create Profile Dark](docs/visual/s02-create-profile-dark.png) | ![Home Empty](docs/visual/s06-home-clean.png) |

| Home (Light) | Home (Dark) | Fresh Page + IME |
|---|---|---|
| ![Home Light](docs/visual/s06-home-light.png) | ![Home Dark](docs/visual/s06-home-dark.png) | ![Fresh Page](docs/visual/p3-01-fresh-page.png) |

| After Move to Trash | Trash | Trash After Restore |
|---|---|---|
| ![After Trash](docs/visual/p3-02-after-trash.png) | ![Trash](docs/visual/p3-03-trash.png) | ![Trash After Restore](docs/visual/p3-04-trash-after-restore.png) |

| Insert Block (34 Types) | Format & Color | Block Actions |
|---|---|---|
| ![Insert Block](docs/visual/s13-block-menu.png) | ![Format Color](docs/visual/s14-format-color.png) | ![Block Actions](docs/visual/s15-block-actions.png) |

| Page Actions (Per-Page Options) | Search | Search Filters |
|---|---|---|
| ![Page Actions](docs/visual/s20-page-actions.png) | ![Search](docs/visual/s09-search.png) | ![Search Filters](docs/visual/s10-search-filters.png) |

| Assistant (Off by Default) | Inbox | Settings (Light) |
|---|---|---|
| ![Assistant](docs/visual/s40-assistant.png) | ![Inbox](docs/visual/s43-inbox.png) | ![Settings Light](docs/visual/s44-settings-light.png) |

| Settings (Dark) | New Menu | Workspace Menu |
|---|---|---|
| ![Settings Dark](docs/visual/s44-settings-dark.png) | ![New Menu](docs/visual/s07-new-menu.png) | ![Workspace Menu](docs/visual/s08-workspace-menu.png) |

## Architecture

- `crates/meteon-core/` — document model, 34 block types, Markdown + lossless JSON round-trips, shortcuts & inline triggers, content-hashed attachment store (`assets.rs`), rich text, command layer, privacy-safe search, databases, tasks, calendar, journal, canvas, mind map, graph, flashcards, encryption.
- `src/save_worker.rs` — debounced (500 ms) background save queue with atomic flush and error reporting.
- `src/design/` — linear sRGB light/dark tokens, typography scale, motion curves, embedded Lucide SVGs (`assets/icons/`), Meteon mark (`assets/brand/meteon-mark.svg`).
- `src/components/` — custom `#[tessera]` component kit (zero Material 3 widget appearances).
- `src/screens/` — onboarding, home, search, full block editor & sheets, databases, assistant, inbox, settings, workspaces & tools.
- `src/platform/android.rs` — safe JNI helpers (`with_local_frame`, exception clearing, cached `getFilesDir`, `uiMode`, `fontScale`, `ClipboardManager`).

## Current Status

- **Phase 1** (Bugs 1–14, command layer, undo history, incremental saves, Trash safety, fresh-install onboarding): **Tested** & **Verified on emulator**.
- **Phase 2** (34 block types, shortcuts & triggers, tables/columns/tabs, synced blocks, backlinks, per-page options, attachments core, auto-focus IME): **Tested** & core flows **Verified on emulator**.
- **Phase 3** (Recursive Home tree, `last_opened_at` Recents, favorite reordering, clean empty page title, privacy-safe search, upgraded Comments & History, full Workspaces screen, Help sheet, fresh-to-restore flow): **Tested** (58/58 workspace tests passing) & core fresh-to-restore flow **Verified on emulator** (API 35, zero crashes).
- See [docs/STATUS.md](docs/STATUS.md) and [docs/BACKLOG.md](docs/BACKLOG.md) for exact status and open gaps.

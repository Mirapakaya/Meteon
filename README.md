# Meteon 4.0 (Android, Rust)

A private, offline-first workspace for notes, databases, tasks, journals, flashcards, and canvases — built in **Rust** with **Tessera 4.0** for Android (`org.phireox.meteon`).

- Plain Markdown files stored locally on device (no account, no cloud, no telemetry).
- Optional assistant (off by default, requires your own API key and explicit consent before sending notes).
- Legacy repository (read-only): [Mirapakaya/Meteon-3.0.0](https://github.com/Mirapakaya/Meteon-3.0.0).

## Download

Latest alpha build (debug-signed until production signing secrets are added to repository Actions secrets):

- Release: [v4.0.0-alpha.1](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.1)
- APK: `Meteon_4.0.0-alpha.1_arm64.apk` (`17,206,861` bytes)
- SHA-256: `c06c3621ec06ed95ea98aeb6b28b2d7f6d3584fd9d0456882157019b8f514b35`
- CI run: [51970098705](https://github.com/Mirapakaya/Meteon/actions/runs/51970098705) (`verify`, `android-apk`, `emulator-smoke` passed on API 35 + `lavapipe`)

## Screenshots (Android Emulator, API 35)

Captured from the rebuilt zero-Material UI using vendored Lucide SVG icons and bundled OFL fonts (`Inter`, `Source Serif 4`, `JetBrains Mono`) with a debug-only seeded vault.

| Home (Light) | New Menu | Workspace Menu |
|---|---|---|
| ![Home](docs/visual/s06-home-light.png) | ![New Menu](docs/visual/s07-new-menu.png) | ![Workspace Menu](docs/visual/s08-workspace-menu.png) |

| Search | Search Filters | Page Editor |
|---|---|---|
| ![Search](docs/visual/s09-search.png) | ![Search Filters](docs/visual/s10-search-filters.png) | ![Page Editor](docs/visual/s11-page.png) |

| Page Actions (OFL Fonts) | Assistant (Off by Default) | Inbox |
|---|---|---|
| ![Page Actions](docs/visual/s20-page-actions.png) | ![Assistant](docs/visual/s40-assistant.png) | ![Inbox](docs/visual/s43-inbox.png) |

| Settings (Light) | Settings (Dark) |
|---|---|
| ![Settings Light](docs/visual/s44-settings-light.png) | ![Settings Dark](docs/visual/s44-settings-dark.png) |

## Architecture

- `crates/meteon-core/` — document model, rich text, block editor, databases (11 layouts + 22 rollups + formulas + automations), tasks, calendar, journal, canvas, mind map, graph, flashcards, search, encryption, Markdown persistence.
- `src/design/` — linear sRGB light/dark tokens, typography scale, motion curves, embedded Lucide SVGs (`assets/icons/`), Meteon mark (`assets/brand/meteon-mark.svg`).
- `src/components/` — custom `#[tessera]` component kit (zero Material 3 widget appearances).
- `src/screens/` — onboarding, home, search, page & sheets, databases, assistant, inbox, settings, tools.
- `src/platform/android.rs` — safe JNI helpers (`with_local_frame`, exception clearing, cached `getFilesDir`, `uiMode`, `fontScale`).

## Current Status

- Verified host checks: `cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo test --workspace` (38/38 passed, including 1,000-page scale test), `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo tessera check` (0 warnings).
- See [docs/STATUS.md](docs/STATUS.md) and [docs/BACKLOG.md](docs/BACKLOG.md) for verified items and open work.

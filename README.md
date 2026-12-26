# Meteon

Private, offline-first personal workspace for Android — built in **Rust** with **Tessera 4.0** (GPU-rendered native UI, zero WebView, zero React, zero TypeScript, zero JavaScript).

> **Download Android APK:** [**Meteon v4.0.0-alpha.1 (ARM64 Preview)**](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.1) · [`Meteon_4.0.0-alpha.1_arm64.apk`](https://github.com/Mirapakaya/Meteon/releases/download/v4.0.0-alpha.1/Meteon_4.0.0-alpha.1_arm64.apk) (`17.5 MB`, `debug-signed-alpha`, SHA-256 `4f3c012524e8d3806e0aab73ab55b1f0092a50b4766970bc8565720a61f316c0`)
>
> **Legacy 3.0.0 repo:** [`Mirapakaya/Meteon-3.0.0`](https://github.com/Mirapakaya/Meteon-3.0.0) (preserved read-only).

## Screenshots (Android API 35 — Dark Mode)

Captured directly from CI emulator run [`51936092058`](https://github.com/Mirapakaya/Meteon/actions/runs/51936092058) (`pixel_6`, `1080×2400 @ 420dpi`, `-gpu lavapipe`, commit `3a6047d`).

| Splash | Home | Navigation Drawer | Tasks | Journal |
| :---: | :---: | :---: | :---: | :---: |
| ![Splash](docs/screenshots/emulator-01-splash.png) | ![Home](docs/screenshots/emulator-02-home.png) | ![Drawer](docs/screenshots/emulator-03-drawer.png) | ![Tasks](docs/screenshots/emulator-04-tasks.png) | ![Journal](docs/screenshots/emulator-05-journal.png) |

| Inbox | Settings | Offline Search | Assistant Sheet | Page Editor |
| :---: | :---: | :---: | :---: | :---: |
| ![Inbox](docs/screenshots/emulator-06-inbox.png) | ![Settings](docs/screenshots/emulator-07-settings.png) | ![Search](docs/screenshots/emulator-08-search.png) | ![Assistant](docs/screenshots/emulator-09-assistant.png) | ![Editor](docs/screenshots/emulator-10-editor.png) |

## Architecture

- **`crates/meteon-core/`** — Pure-Rust domain & persistence engine:
  - Plain-Markdown atomic vault persistence & registry (`repository.rs`, `storage.rs`)
  - Block & rich-text inline mark models (`editor.rs`, `rich_text.rs`, `markdown.rs`)
  - Encryption (`AES-256-GCM` + `PBKDF2-HMAC-SHA256`), non-destructive migration (`migration.rs`)
  - Databases: 19 property types, 22 rollup aggregations, formulas, nested AND/OR filters, automations, CSV import/export (`database.rs`, `formula.rs`)
  - Tasks, recurrence & 42-cell Gregorian calendar (`tasks.rs`, `clock.rs`, `import_export.rs` `.ics`)
  - Offline fuzzy/tag/exclude search (`search.rs`), graph (`graph.rs`), mind map (`mindmap.rs`), JSON Canvas (`canvas.rs`), PDF notes sidecar (`pdf_notes.rs`), SM-2 flashcards (`flashcards.rs`), 19 offline templates (`templates.rs`), local comments (`comments.rs`)
  - Optional AI assistant state with consent preview, sensitive-page exclusion, and key redaction (`assistant.rs`)
- **`src/`** — Pure-Rust **Tessera 4.0** GPU UI, async AI worker (`ai_worker.rs`, `ai_client.rs`), i18n (`EN/ES/PT/RU`), linear sRGB design tokens (`design/tokens.rs`), motion curves (`motion.rs`), and Android JNI bridge (`platform/android.rs`).
- **`gen/android/`** — Generated Tessera `GameActivity` packaging scaffold (`org.phireox.meteon`, `compileSdk = 35`, `minSdk = 24`, ProGuard keep rules, zero manual Java/Kotlin app logic).

## Privacy

- 100% offline-first; no accounts, login, signup, subscriptions, paywalls, meetings, cloud sync, ads, or analytics.
- Cloud backup and device transfer disabled (`android:allowBackup="false"` + `data_extraction_rules.xml`).
- The optional AI assistant is off by default and only connects after explicit per-send confirmation.

## Building & Checking

```bash
cargo fmt --all -- --check
cargo check --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo tessera android build --release --arch arm64 --format apk
```

## Current Status & Known Gaps

- **Verified:** `cargo fmt`, `cargo check`, `cargo test --workspace` (38 passed, 0 failed), `cargo clippy -D warnings`, signed ARM64 APK build (18 bundled Material SVG icon assets), and 10 dark-mode Android API 35 emulator screenshots (`0` crashes, `0` missing-asset warnings).
- **Signing:** `v4.0.0-alpha.1` is signed with a temporary `debug-signed-alpha` keystore until the production keystore secrets are added to this repository.
- **In progress (see [`docs/BACKLOG.md`](docs/BACKLOG.md)):** neutral/transparent icon buttons, white text on filled accent buttons, `Snap` toolbar label fit, unified multi-block rich-text editor surface, freehand GPU Canvas strokes, PDF binary viewer UI, bundled fonts, Android JNI bridges (SAF picker, Photo Picker, Keystore, AlarmManager, Share Intent, Widgets), and TalkBack/AccessKit support.

## License

Apache-2.0

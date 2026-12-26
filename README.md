# Meteon — Android Rust Edition

Private, offline-first personal workspace for Android — built entirely in **Rust** with **Tessera 4.0** (GPU-rendered native UI, zero WebView, zero React, zero TypeScript, zero JavaScript).

> **Branch note:** This `android-rust-rewrite` branch holds the pure-Rust Android rewrite. The original `main` branch remains untouched and preserved.

## Architecture

- **`crates/meteon-core/`** — Pure-Rust domain & persistence engine (14 unit tests):
  - `model.rs` — Pages, folders, routes, local profile, preferences, comments, snapshots
  - `editor.rs` — Block document model (28 block kinds), slash commands, undo/redo history
  - `markdown.rs` — Markdown ↔ BlockDoc parser/serializer preserving unknown YAML frontmatter keys
  - `encryption.rs` — AES-256-GCM + PBKDF2-HMAC-SHA256 (`600,000` iterations) compatible with existing Meteon encrypted notes
  - `storage.rs` — Atomic writes, path-traversal protection, local backup/restore
  - `database.rs` — 19 property types, 11 views (`Table`, `Board`, `Calendar`, `List`, `Gallery`, `Timeline`, `Chart`, `Form`, `Dashboard`, `Map`, `Feed`), filter/sort/group, safe formula evaluation, CSV export
  - `tasks.rs` — Tasks, subtasks, priority, recurrence, calendar modes (no meetings)
  - `templates.rs` — 19 offline built-in templates across 6 categories
  - `search.rs` — Offline full-text, fuzzy, `#tag`, and `-exclude` search
  - `graph.rs` — Wiki-link extraction, backlinks, global/local link graph
  - `canvas.rs` — JSON Canvas 1.0 round-trip model
  - `flashcards.rs` — SM-2 spaced repetition scheduler
  - `assistant.rs` — Optional AI state (disabled by default, consent preview, excludes locked/encrypted pages, secret redaction)
- **`src/`** — Pure-Rust **Tessera 4.0** declarative GPU UI covering all 16 destinations (`Home`, `Page`, `Database`, `Canvas`, `Tasks`, `Calendar`, `Journal`, `Inbox`, `Templates`, `Search`, `Graph`, `Flashcards`, `Files`, `Archive`, `Trash`, `Settings` + optional `Assistant` sheet).
- **`gen/android/`** — Generated Tessera `GameActivity` packaging scaffold (`org.phireox.meteon`, `compileSdk = 35`, `minSdk = 24`, zero Kotlin/Java application logic).

## Privacy & Exclusions

- 100% offline-first; no accounts, login, signup, subscriptions, paywalls, upgrade prompts, meetings, teamspaces, cloud sync, ads, or analytics.
- The optional AI assistant is off by default and is the only feature permitted to touch the network (only after explicit per-send confirmation).

## Building & Checking

```bash
cargo fmt --all -- --check
cargo check --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo tessera android build --release --arch arm64 --format apk
```

## Known Limitations (Honest Status)

- **Android TalkBack / Accessibility:** Per the official Tessera platform documentation, AccessKit screen-reader adapters are not yet connected on Android. Semantic labels are populated on controls for future support.
- **Native JNI bridges:** File/photo picker (SAF), Android Keystore credential storage, and scheduled system AlarmManager notifications currently expose clean isolated Rust interfaces in `src/platform/android.rs` and await full Android JNI host wiring.
- **UI depth:** All 16 routes and real core data models are implemented and compiled in Rust; advanced visual canvas freehand gestures, drag-to-reorder block handles, and full 11-view database layouts (Calendar grid, Timeline bars, Chart drawing, Map pins) can be expanded iteratively on top of the verified `meteon-core` engine.

## License

Apache-2.0

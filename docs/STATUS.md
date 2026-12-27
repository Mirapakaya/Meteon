# Meteon 4.0 — Status

Last verified commit: `313f1e5` on `android-rust-rewrite`.
CI run: [52061014089](https://github.com/Mirapakaya/Meteon/actions/runs/52061014089) — all 3 jobs passed (`Rust checks & tests` 1m15s, `Android APK (arm64)` 5m44s, `Emulator Verification (x86_64)` 9m15s).
Published release: [v4.0.0-alpha.3](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.3) (`Meteon_4.0.0-alpha.3_arm64.apk`, `17,796,685` bytes, `debug-signed-alpha`, SHA-256 `91db1fe49e0d84feffe128afdce1fe9ca6fd3f4833477f42a5803d067bd8c7ec`).

Status vocabulary: `Not started`, `In progress`, `Tested`, `Verified on emulator`, `Verified on phone`.

## What a User Can Do Now (Phases 1 & 2)

- Fresh installs open **Create your profile** → **Use case** → **Tips** → clean empty **Home** with zero sample travel database; dark-mode disabled `Next` button renders cleanly muted (`Verified on emulator`).
- Creating a new page opens the editor, auto-focuses the title editor after mount, raises the Android soft keyboard, accepts typing immediately, and persists both `.md` (`meteon_id`) and `.meteon/blocks/<id>.json` across `am force-stop` (`Verified on emulator` — `Phase2TitleUntitled` saved & reopened).
- Insert and edit **all 34 block types** (`Paragraph`, `Heading 1–4`, `Bullet`, `Numbered`, `To-do`, `Toggle`, `Toggle heading`, `Callout`, `Quote`, `Divider`, `Code`, `Equation`, `Diagram`, `Contents`, `Breadcrumb`, `Table`, `Columns`, `Tabs`, `Image`, `Video`, `Audio`, `PDF`, `File`, `Bookmark`, `Page link`, `Embed page`, `Database`, `Canvas`, `Synced block`, `Button`, `Date`) with lossless JSON + readable Markdown round-trips (`Tested` in `phase2_editor.rs`; scrollable `Insert block` sheet `Verified on emulator`).
- Fix Markdown table serialization so multi-row tables round-trip as one table block (`Tested`).
- Use Markdown shortcuts (`# `..`#### `, `- `, `1. `, `[] `, `[x] `, `> `, `" `, `---`, ```` ``` ````, `$$ `, `!> `), inline `/`, `@`, `[[` trigger bar, synced block propagation + `Unsync` + `"Source deleted"` state, live backlinks, `"Page deleted"` broken-link state, and `Table`/`Tabs`/`Columns` controls (`Tested`).
- Use **Format & Color** (`B`, `I`, `U`, `S`, `` ` `` + persisted text color swatches) and **Block actions** (`Duplicate block`, `Copy block link`, `Comment`, `Delete block`, `Turn into`) (`Tested`; sheets `Verified on emulator`).
- Configure **per-page options** (`Font`: Default/Serif/Mono, `Small text`, `Full width`) saved to `workspace.json` (`Verified on emulator` — `"font": "serif"` confirmed in `run-as` dump).
- Use `Code` block language cycling, `Wrap` toggle, and Android `ClipboardManager` JNI copy helper (`Tested`; clipboard tap on phone pending).
- Store attachments via content-hashed `assets.rs` (`SHA-256` dedupe, path-traversal guard, reference-safe deletion) (`Tested`).

## Verification Matrix

- Host checks (`cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo test --workspace` **55/55**, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo tessera check` 0 warnings): **Tested**.
- `crates/meteon-core/tests/phase2_editor.rs` (5 tests: all 34 block kinds round-trip incl. Telugu & emoji, shortcuts/triggers, table/tabs/color/turn-into/duplicate, synced blocks/backlinks/ancestors/TOC/page options, attachments dedupe & refcount): **Tested**.
- Fresh-install onboarding (light & dark), auto-focus + IME title typing, `Insert block` (34 types), `Format & Color`, `Block actions`, `Page actions` (no toast overlap), force-stop persistence, and `run-as` vault dump (`emulator-crash.txt` = 0 bytes, zero `api_key`, `"databases": []`, `"font": "serif"`): **Verified on emulator** (API 35).

## Still Broken / Open Gaps

- New page default title starts as `"Untitled"` text instead of empty `""` with placeholder `"New page"`, so auto-focus typing prepended to `"Untitled"` (`"Phase2TitleUntitled"`). Fix in Phase 3 by passing `""` on `create_page` (while keeping `display_title()` as `"Untitled"`).
- Android **SAF / Photo Picker JNI** is not yet wired (`capabilities().saf_picker == false`), so media blocks currently edit vault paths + captions honestly rather than launching the system file picker.
- Mid-word wrapping inside editable `text_input` (`"Pri / vate"`) is an upstream `tessera-components` 4.1.0 limitation (`glyphon::Wrap::Glyph`, `set_wrap` is `pub(crate)`).
- Telugu/swipe/voice/autocorrect IME tests, cross-block selection handles, and drag-to-reorder blocks are **Not started** on a physical device/emulator.
- Visual polish: `s43-inbox.png` subtitle bottom spacing; live dynamic `uiMode` dark-mode switch without relaunch.
- Remaining phases (3–9): Home/tree/search/trash/history/comments/onboarding end-to-end taps, databases (1,000 rows), tasks/reminders (`AlarmManager`), canvas/mind-map/graph/flashcards/PDF, import/export/backup/encryption UI, assistant streaming/mock-server, languages/TalkBack/widgets.
- Production keystore signing: copy `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`, and `ANDROID_KEY_ALIAS` from `Mirapakaya/Meteon-3.0.0` → `Mirapakaya/Meteon` Settings → Secrets → Actions.
- Real Android phone testing: **Not started**.

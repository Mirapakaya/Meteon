# Meteon 4.0 — Status

Last verified commit: `da32af3` on `android-rust-rewrite`.
CI run: [52067047074](https://github.com/Mirapakaya/Meteon/actions/runs/52067047074) — all 3 jobs passed (`Rust checks & tests` 1m44s, `Android APK (arm64)` 6m52s, `Emulator Verification (x86_64)` 10m40s).
Published release: [v4.0.0-alpha.4](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.4) (`Meteon_4.0.0-alpha.4_arm64.apk`, `17,993,293` bytes, `debug-signed-alpha`, SHA-256 `bb4a0d54666e73d2db08c64c78becbcc9b0ada50decd472c7322ddae4f4b75ae`).

Status vocabulary: `Not started`, `In progress`, `Tested`, `Verified on emulator`, `Verified on phone`.

## What a User Can Do Now (Phases 1–3)

- Fresh installs open **Create your profile** → **Use case** → **Tips** → clean empty **Home** with zero sample travel database; dark-mode disabled `Next` button renders cleanly muted (`Verified on emulator`).
- Create a new page starting with an empty title (`""`) instead of `"Untitled"`, auto-focus the title editor, raise the Android soft keyboard, type immediately (`"FreshNote"`), move it to **Trash**, restore it from **Trash**, and keep it persisted across `am force-stop` (`Verified on emulator` — `p3-01`..`p3-04`, `p1-09-after-forcestop.png`, `run-as` vault dumps verified `trashed_at: 1798352490` → `trashed_at: null`).
- Browse **Home** with a recursive cycle-safe page tree (max depth 6, orphans stay visible), **Recents** sorted strictly by `last_opened_at`, **Favorites** up/down reorder buttons, live multi-vault switcher, and a working **Help** bottom sheet (`Tested` in `phase3_workspace.rs`; recursive tree & favorite arrows `Verified on emulator` in `s06-home-light.png` / `s06-home-dark.png`).
- Use **privacy-safe Search** (`search_workspace`): locked and encrypted page bodies and comments are excluded from indexing and snippets; indexes titles, unlocked blocks, unlocked comments, file names, tags, and database row titles with persisted recent searches and `Dp(62.0)` subtitle row spacing (`Tested`; Search & Inbox spacing `Verified on emulator` in `s09-search.png` / `s43-inbox.png`).
- Use upgraded **Comments** (`Open` / `Resolved` / `All` filters, inline `Reply`, `Resolve`/`Reopen`, `Delete`; locked-guarded) and **History** (5-minute throttled auto-snapshots, cap 40, Markdown preview before restoring) (`Tested` in `phase3_workspace.rs`; initial auto-snapshot verified in `run-as` dump).
- Manage local vaults in the full **Workspaces** screen (list/switch with full UI state reset, create & switch, rename, delete with exact typed-name confirmation) (`Tested`).
- Insert and edit **all 34 block types** with lossless JSON + readable Markdown round-trips, shortcuts (`# `..`#### `, `- `, `1. `, `[] `, `[x] `, `> `, `" `, `---`, ```` ``` ````, `$$ `, `!> `), inline `/`/`@`/`[[` triggers, synced blocks, live backlinks, `Format & Color`, `Block actions`, per-page `Font`/`Small text`/`Full width`, `Code` wrap & clipboard copy, and content-hashed attachments (`Tested`; core editor sheets `Verified on emulator`).

## Verification Matrix

- Host checks (`cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo test --workspace` **58/58**, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo tessera check` 0 warnings): **Tested**.
- `crates/meteon-core/tests/phase3_workspace.rs` (3 tests: recursive cycle-safe tree & orphan visibility & `last_opened_at` Recents & favorite reorder; privacy-safe search excluding locked/encrypted bodies & comments; comments CRUD, locked guard, 300s auto-snapshot throttle, and workspace delete guard): **Tested**.
- Fresh-install onboarding → create `FreshNote` (clean empty title) → Move to Trash → Trash → Restore → `am force-stop` persistence, recursive Home tree + favorite reorder arrows, `s43-inbox.png` and `s09-search.png` `Dp(62.0)` subtitle spacing, and `run-as` vault dumps (`emulator-crash.txt` = 0 bytes, zero `api_key`, `"databases": []`): **Verified on emulator** (API 35).

## Still Broken / Open Gaps

- Comments inline **Edit** UI is not yet wired (`edit_comment` exists and is tested in `meteon-core`, while the sheet exposes `Reply`, `Resolve`/`Reopen`, and `Delete`).
- New page filename keeps its initial `Untitled-<shortid>.md` stem after typing a title (safe because identity uses `meteon_id` and YAML frontmatter holds `title: FreshNote`; optional slug sync can be added later).
- Initial auto-snapshot fires on the first save/keystroke (`"title": "F"` observed in `run-as` dump) before the 300s throttle begins; delaying snapshot capture until debounce/blur would produce cleaner first titles.
- Comments reply/resolve/delete, History restore preview, Workspaces create/rename/delete, Help sheet, and Search query filtering on locked pages have not yet been tapped through on the emulator (`Tested` in core tests only).
- Android **SAF / Photo Picker JNI** is not yet wired (`capabilities().saf_picker == false`).
- Mid-word wrapping inside editable `text_input` (`"Pri / vate"`) is an upstream `tessera-components` 4.1.0 limitation (`glyphon::Wrap::Glyph`, `set_wrap` is `pub(crate)`).
- Telugu/swipe/voice/autocorrect IME tests, cross-block selection handles, and drag-to-reorder blocks are **Not started** on a physical device/emulator.
- Live dynamic `uiMode` dark-mode switch without relaunch is **Not started**.
- Remaining phases (4–9): databases (1,000 rows), tasks/reminders (`AlarmManager`), canvas/mind-map/graph/flashcards/PDF, import/export/backup/encryption UI, assistant streaming/mock-server, languages/TalkBack/widgets.
- Production keystore signing: copy `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`, and `ANDROID_KEY_ALIAS` from `Mirapakaya/Meteon-3.0.0` → `Mirapakaya/Meteon` Settings → Secrets → Actions.
- Real Android phone testing: **Not started**.

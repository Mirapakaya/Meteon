# Meteon 4.0 — Status

Last verified commit: `c03690f` on `android-rust-rewrite`.
CI run: [52053086354](https://github.com/Mirapakaya/Meteon/actions/runs/52053086354) — all 3 jobs passed (`Rust checks & tests`, `Android APK (arm64)`, `Emulator Verification (x86_64)`).
Published release: [v4.0.0-alpha.2](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.2) (`Meteon_4.0.0-alpha.2_arm64.apk`, `17,473,101` bytes, `debug-signed-alpha`).

Status vocabulary: `Not started`, `In progress`, `Tested`, `Verified on emulator`, `Verified on phone`.

## What a User Can Do Now (Phase 1)

- Fresh installs open **Create your profile** → **Use case** → **Tips** → clean empty **Home** with zero sample travel database (`Verified on emulator`).
- Create pages that open directly in the editor and persist both readable Markdown (`files/vault/*.md` with `meteon_id`) and lossless block state (`files/vault/.meteon/blocks/<id>.json`) across force-stop and relaunch (`Verified on emulator`).
- Split, merge/backspace, delete, indent/outdent, reorder, and format (`B`/`I`/`U`/`S` Markdown markers) blocks through `meteon-core` commands with per-page undo/redo history and typing-pause coalescing (`Tested`).
- Move pages with cycle protection across all valid targets, deep-duplicate pages preserving parent/cover/tags/blocks/database links, trash subtrees, restore trashed pages, delete forever, and empty Trash with confirmation dialogs (`Tested`).
- Keep provider API keys out of `workspace.json` (stored in `config_dir/provider_secrets.json`, mode `0600` on Unix) (`Tested` + `Verified on emulator` vault dump).
- Back up corrupt `workspace.json` to `.meteon/workspace.json.corrupt.<ts>.bak` and enter read-only guard instead of overwriting user data (`Tested`).
- Save incrementally off the UI thread via debounced `SaveWorker` (500 ms) with `.meteon/journal.json` crash recovery and surfaced Retry banner on write error (`Tested`).
- Display cold-start light and dark modes on Home, Onboarding, Block Menu, and Page Editor (`Verified on emulator`).

## Verification Matrix

- Host checks (`cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo test --workspace` **50/50**, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo tessera check` 0 warnings): **Tested**.
- Phase 1 unit & regression suite (`crates/meteon-core/tests/phase1_bugs.rs`, 12 tests covering bugs 1, 3, 4, 5, 7, 8, 9, 12, 13, 14, locked-page guards, and 20 mixed blocks lossless roundtrip): **Tested**.
- Fresh install onboarding (`S02`→`S03`→`S04`→clean `Home`), `New page`, `Basic blocks` grid (`S13`), `Page actions` (`S20`), `Home` light & dark, force-stop persistence, and `run-as` vault inspection (`emulator-crash.txt` = 0 bytes, zero `api_key`, zero sample DB): **Verified on emulator** (API 35).

## Still Broken / Open Gaps

- `adb shell input text "Phase1Note"` immediately after opening a newly created page did not type into `Untitled` (initial `auto_focus` timing / IME attachment not yet connected to newly mounted `TextInputController`). Real touch-to-focus + typing + IME testing stays in **Phase 2**.
- Interactive emulator verification of **Move to**, **Trash → Restore / Delete forever / Empty Trash**, **Undo / Redo**, and **Split / Delete block** taps is still **Tested** only (unit tests pass; not yet tapped end-to-end on emulator).
- Visual polish items noticed in API 35 screenshots:
  - `s11-page.png`: To-do text wraps mid-word (`"Pri / vate"`); right hairline divider in `KeyboardToolbar` slightly overlaps the `↓` icon edge.
  - `s06-home-dark.png` / onboarding dark mode: disabled `Next` button alpha blends too saturated over `#1F1F1F` (linear sRGB alpha).
  - `p1-07`/`p1-08`: `"Page created"` toast remains visible over bottom sheets instead of auto-dismissing / positioning above sheets.
  - `s43-inbox.png`: subtitle `"Due today · Tasks"` sits close to the bottom hairline border.
- Live dynamic `uiMode` dark-mode switch without relaunch is not yet wired.
- `Upload photo (optional)` on onboarding is static text until the Photo Picker JNI bridge lands.
- Remaining feature phases (2–9): full rich-text selection/handles & attachments, search/history/comments polish, database builders & 1,000-row UI smoothness, reminders/AlarmManager, canvas/graph/PDF, backup/restore/encryption UI, assistant streaming/tools/mock-server tests, languages/TalkBack/widgets.
- Production keystore signing: copy `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`, and `ANDROID_KEY_ALIAS` from `Mirapakaya/Meteon-3.0.0` → `Mirapakaya/Meteon` Settings → Secrets → Actions.
- Real Android phone testing: **Not started**.

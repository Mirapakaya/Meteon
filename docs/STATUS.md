# Meteon 4.0 — Status

Last verified commit: `a24afa0` (on top of Phase 4 core/UI `dd80cad`) on `android-rust-rewrite`.
CI run: [52078274401](https://github.com/Mirapakaya/Meteon/actions/runs/52078274401) — all 3 jobs passed (`Rust checks & tests` 1m26s, `Android APK (arm64)` 6m56s, `Emulator Verification (x86_64)` passed, `emulator-crash.txt` = 0 bytes).
Published release: [v4.0.0-alpha.5](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.5) (`Meteon_4.0.0-alpha.5_arm64.apk`, `19,074,637` bytes, `debug-signed-alpha`, SHA-256 `fe87a5e5863d53c9db2ab46781c2ef9f5ac5300dc5e5878efb9169ce5cd470ad`).

Status vocabulary: `Not started`, `In progress`, `Tested`, `Verified on emulator`, `Verified on phone`.

## What a User Can Do Now (Phases 1–4)

- **Databases (Phase 4):**
  - Create new local databases from Home **New menu → Database**, and see **all** workspace databases listed under `Private` (`Verified on emulator` — `s07-new-menu.png` + `Travel Log` in `s06-home-light.png`).
  - Use **all 19 property types** (`Text`, `Number`, `Select`, `Multi-select`, `Status`, `Date`, `Checkbox`, `URL`, `Email`, `Phone`, `Files`, `Created time`, `Last edited`, `Relation`, `Rollup` w/ all 22 ops, `Formula` w/ `#ERR:` safety, `Button` local action, `Place` offline coords, `Profile`) with backward-compatible JSON serialization (`Tested` in `phase4_databases.rs`).
  - Browse **Table** (virtualized `lazy_column` + live footer totals `Rating: Average (4.67)`), **Board** (dynamic option-ordered columns w/ `+ New`), **Calendar** (real Monday-first month grid w/ prev/next/Today), **Gallery** (virtualized 2-column cards), **Layout picker** (all 11 layouts), **View settings** (editable Name/Description, Properties, Filters, Sort & group, Color rules, Automations, Row open mode, Import CSV, **real Export CSV to `<vault>/exports/`**), and **editable Row Detail Peek** (all 19 fields, Sub-items, Duplicate, Delete confirm) (`Verified on emulator` — `p4-01`..`p4-07`).
  - Also implemented (virtualized/dynamic): **List**, **Timeline** (real date spans), **Chart** (dynamic property selector), **Dashboard** (live KPIs + breakdown), **Map** (offline coordinate scatter canvas, zero tile requests), **Feed** (card stream), and **Form** (multi-property submission) (`Tested` core helpers + compiled in APK).
  - Precomputed `filtered_sorted_indices` cached by `(db_id, db_rev, db_query)` so **1,000-row** filter + sort + group + persist + reload completes smoothly (~30 ms in debug test) (`Tested` in `phase4_databases.rs`).
  - Home floating dock is now hidden on `Route::Database(_)` so database rows and bottom sheets have full vertical space (`Verified on emulator`).
- **Home, Tree, Search, Trash, History, Comments & Workspaces (Phase 3):** fresh-install → create `FreshNote` (empty default title) → Move to Trash → Trash → Restore → `am force-stop` persistence, recursive cycle-safe tree, `last_opened_at` Recents, favorite reordering, privacy-safe search, upgraded Comments & History, and local Workspaces CRUD (`Tested` & core flow `Verified on emulator`).
- **Full Block Editor & Attachments (Phase 2):** all 34 block types, shortcuts & inline triggers, synced blocks, backlinks, Format & Color, Block actions, per-page options, auto-focus IME, and content-hashed attachment store (`Tested` & core sheets `Verified on emulator`).
- **Foundation & Safety (Phase 1):** command layer, undo history, debounced `SaveWorker`, `.meteon/journal.json`, corrupt `workspace.json` backup guard, secrets separation, and clean onboarding (`Tested` & `Verified on emulator`).

## Verification Matrix

- Host checks (`cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo test --workspace` **62/62**, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo tessera check` 0 warnings): **Tested**.
- `crates/meteon-core/tests/phase4_databases.rs` (4 tests: all 19 property types & legacy JSON compat; cross-DB Relation + 22 Rollup ops + Formula error safety + Button + Automations + Profile; property CRUD, cycle-safe sub-items, bulk ops, offline coords/calendar/timeline/chart/CSV; 1,000-row filter+sort+group+persist+reload): **Tested**.
- API 35 emulator (`v4.0.0-alpha.5`, `a24afa0`, `emulator-crash.txt` = 0 bytes): `p4-01-db-table.png`, `p4-02-db-row-peek.png`, `p4-03-db-board.png`, `p4-04-db-calendar.png`, `p4-05-db-gallery.png`, `p4-06-db-layout-picker.png`, `p4-07-db-settings.png`, `s07-new-menu.png`, `s09-search.png`, `s43-inbox.png`: **Verified on emulator**.

## Still Broken / Open Gaps

- **Back-press double-pop investigation:** Android `keyevent 4` jumped from `row_detail_sheet` straight to `Home` in CI run `52075448831` (tapping the scrim dismissed the sheet cleanly without popping `Route::Database`); inspect `system_back_handler` / `TesseraGameActivity` back dispatch on API 35.
- **Database UI gaps (core already tested):** `Rollup` relation/target/op pickers, `Button` action target editor, and `Number` format selector are not yet exposed inline in `properties_sheet`; `Timeline`, `Chart`, `Dashboard`, `Map`, `Feed`, `List`, `Form`, `Properties`, `Filters`, `Sort & group`, `Color rules`, `Automations`, `Import CSV`, and real `Export CSV` to `exports/<name>.csv` have not yet been tapped through on the emulator.
- `Board` drag-and-drop between columns and horizontal scrolling for 4+ `Table` columns remain **Not started**.
- Phase 3 open items: inline **Edit** button in Comments UI (`edit_comment` tested in core), optional filename slug sync after first title edit, debounce first auto-snapshot.
- Android **SAF / Photo Picker JNI**, cross-block selection handles, drag-to-reorder blocks, Telugu/swipe/voice IME checks, dynamic `uiMode` dark-mode switch without relaunch: **Not started**.
- Remaining phases (5–9): tasks/calendar/reminders (`AlarmManager`)/inbox/journal/templates, canvas/mind-map/graph/flashcards/tags/PDF, import/export/backup/encryption UI, assistant streaming/mock-server, languages/TalkBack/widgets/sync.
- Production keystore signing: copy `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`, and `ANDROID_KEY_ALIAS` from `Mirapakaya/Meteon-3.0.0` → `Mirapakaya/Meteon` Settings → Secrets → Actions.
- Real Android phone testing (including 1,000-row scroll smoothness): **Not started**.

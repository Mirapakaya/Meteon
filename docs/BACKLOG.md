# Meteon 4.0 — Backlog

Status vocabulary: `Not started`, `In progress`, `Tested`, `Verified on emulator`, `Verified on phone`.

## Foundation & Build
- [x] Pure Rust + Tessera 4.0 Android app (`org.phireox.meteon`), zero React/TS/WebView/M3 widgets — **Verified on emulator**
- [x] All `src/components/` helpers converted to `#[tessera]` (`cargo tessera check` 0 warnings in CI) — **Tested**
- [x] 139 vendored Lucide SVGs + `icon_for_emoji()` fallback — **Verified on emulator**
- [x] 8 bundled OFL fonts (`Inter`, `Source Serif 4`, `JetBrains Mono`) — **Verified on emulator**
- [x] `ThemeMode::System` default + cold-start light/dark mode — **Verified on emulator**
- [x] CI `verify`, `android-apk` (`release_tag` + synced release notes), and API 35 `lavapipe` emulator checks green (`52053086354`) — **Tested**
- [ ] Copy production keystore secrets (`ANDROID_KEYSTORE*`) from `Mirapakaya/Meteon-3.0.0` — **Not started**
- [ ] Live dynamic `uiMode` dark-mode switch refresh without relaunch — **Not started**

## Phase 1 — Bugs 1–14, Store, Commands & Undo
- [x] Bug 1: Enter split, Backspace merge/convert, Delete block commands + toolbar buttons — **Tested** (`phase1_bugs.rs`)
- [x] Bug 2: Fresh empty vaults start on onboarding (`S02`→`S03`→`S04`→clean `Home`) — **Verified on emulator** (`s02-create-profile.png`, `s03-use-case.png`, `s04-tips.png`, `s06-home-clean.png`)
- [x] Bug 3: API keys excluded from `workspace.json` (`provider_secrets.json`, `0600` on Unix) — **Verified on emulator** (`run-as` dump)
- [x] Bug 4: Per-page undo/redo history with typing-pause coalescing (`title`, toggle, move, block ops) — **Tested** (`phase1_bugs.rs`)
- [x] Bug 5: Debounced (500 ms) background `SaveWorker` + incremental dirty-only writes + `.meteon/journal.json` — **Tested** (`phase1_bugs.rs`)
- [x] Bug 6: Title and block `TextInputController`s keyed by stable ID + revision (`bare_input`) — **Tested** (auto-focus IME attachment still needs Phase 2 emulator verification)
- [x] Bug 7: Cycle-safe `move_page` + full searchable target list — **Tested** (`phase1_bugs.rs`)
- [x] Bug 8: Subtree trash, restore (with root promotion), permanent delete & empty Trash confirmations — **Tested** (`phase1_bugs.rs`)
- [x] Bug 9: Corrupt `workspace.json` backed up & guarded read-only with Retry banner — **Tested** (`phase1_bugs.rs`)
- [x] Bug 10: Markdown / block save errors propagated (no ignored `let _ =` writes) — **Tested**
- [x] Bug 11: Real vaults contain zero sample travel database (`seed-debug` gated to debug builds) — **Verified on emulator** (`workspace.json` `"databases": []`)
- [x] Bug 12: New database rows have no hard-coded status/date values — **Tested** (`phase1_bugs.rs`)
- [x] Bug 13: Deep page duplicate preserves parent, cover, tags, blocks, and linked database — **Tested** (`phase1_bugs.rs`)
- [x] Bug 14: True numbered list ordinals resetting per run and indent — **Tested** (`phase1_bugs.rs`)
- [x] Lossless `.meteon/blocks/<id>.json` + plain Markdown `meteon_id` frontmatter + 20 mixed blocks roundtrip — **Tested** (`phase1_bugs.rs`) & **Verified on emulator** (`run-as` dump)
- [x] Force-stop + relaunch persistence on clean real vault — **Verified on emulator** (`p1-09-after-forcestop.png`)
- [x] Remove stub color toast & gate real `export_backup_to_disk()` in release builds — **Tested** (`android-apk` passed)

## Screens
- [x] S02 Create profile (Fresh) — **Verified on emulator** (`s02-create-profile.png`)
- [x] S03 Use case (Fresh) — **Verified on emulator** (`s03-use-case.png`)
- [x] S04 Tips (Fresh) — **Verified on emulator** (`s04-tips.png`)
- [x] S06 Home Empty (Fresh), Light, Dark — **Verified on emulator** (`s06-home-clean.png`, `s06-home-light.png`, `s06-home-dark.png`)
- [x] S07 New menu popover — **Verified on emulator** (`s07-new-menu.png`)
- [x] S08 Workspace menu popover — **Verified on emulator** (`s08-workspace-menu.png`)
- [x] S09 Search & S10 Filters — **Verified on emulator** (`s09-search.png`, `s10-search-filters.png`)
- [x] S11 Page editor — **Verified on emulator** (`s11-page.png`)
- [x] S13 Block menu grid — **Verified on emulator** (`s13-block-menu.png`)
- [x] S20 Page actions sheet — **Verified on emulator** (`s20-page-actions.png`)
- [x] S40 Assistant (off by default) — **Verified on emulator** (`s40-assistant.png`)
- [x] S43 Inbox — **Verified on emulator** (`s43-inbox.png`)
- [x] S44 Settings (Light & Dark) — **Verified on emulator** (`s44-settings-light.png`, `s44-settings-dark.png`)
- [ ] S01 Splash (cold-start frame before mount) — **Not started**
- [ ] S21–S28 Icon, Cover, Move, Export, History, Comments, Templates — **Not started**
- [ ] S29–S39 Databases (Table, Board, Calendar, Gallery, Layout picker, View settings, Row peek) — **Not started**
- [ ] S49 Tasks, Calendar, Journal, Canvas, Graph, Flashcards, Files/Archive/Trash, Quick Capture — **Not started**

## Phases 2–9
- [ ] Phase 2: Full editor, IME typing/focus, selection handles, rich spans, block colors, attachments — **Not started**
- [ ] Phase 3: Home, tree drag/reorder, search, trash/history/comments emulator verification — **Not started**
- [ ] Phase 4: Databases (all properties/views, 1,000-row smooth scroll) — **Not started**
- [ ] Phase 5: Tasks, calendar, reminders (`AlarmManager`), inbox, journal, templates — **Not started**
- [ ] Phase 6: Canvas, mind map, graph, flashcards, tags, PDF evaluation — **Not started**
- [ ] Phase 7: Import, export, backup/restore, app lock, encryption UI — **Not started**
- [ ] Phase 8: Assistant streaming, tools, undo, 429/503 retry, cancel (mock server tests) — **Not started**
- [ ] Phase 9: Languages, TalkBack/AccessKit, widgets, sync, production signing, physical phone checklist — **Not started**

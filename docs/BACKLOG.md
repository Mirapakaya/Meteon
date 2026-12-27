# Meteon 4.0 — Backlog

Status vocabulary: `Not started`, `In progress`, `Tested`, `Verified on emulator`, `Verified on phone`.

## Foundation & Build
- [x] Pure Rust + Tessera 4.0 Android app (`org.phireox.meteon`), zero React/TS/WebView/M3 widgets — **Verified on emulator**
- [x] All `src/components/` helpers converted to `#[tessera]` (`cargo tessera check` 0 warnings in CI) — **Tested**
- [x] 139 vendored Lucide SVGs + `icon_for_emoji()` fallback — **Verified on emulator**
- [x] 8 bundled OFL fonts (`Inter`, `Source Serif 4`, `JetBrains Mono`) — **Verified on emulator**
- [x] `ThemeMode::System` default + cold-start light/dark mode + dark-mode disabled button — **Verified on emulator**
- [x] CI `verify`, `android-apk` (`release_tag` + synced release notes), and API 35 `lavapipe` emulator checks green (`52078274401`) — **Tested**
- [ ] Investigate `keyevent 4` double-pop on `row_detail_sheet` / `Route::Database` (scrim tap works cleanly) — **Not started**
- [ ] Copy production keystore secrets (`ANDROID_KEYSTORE*`) from `Mirapakaya/Meteon-3.0.0` — **Not started**
- [ ] Live dynamic `uiMode` dark-mode switch refresh without relaunch — **Not started**

## Phase 1 — Bugs 1–14, Store, Commands & Undo
- [x] Bugs 1–14 + command layer + undo history + debounced `SaveWorker` + `.meteon/journal.json` + corrupt backup guard — **Tested** (`phase1_bugs.rs`) & core flows **Verified on emulator**

## Phase 2 — Full Editor & Attachments
- [x] All 34 `BlockKind`s + Markdown table fix + shortcuts/triggers + `Table`/`Tabs`/`Columns` + `SyncedBlock` + backlinks + `assets.rs` — **Tested** (`phase2_editor.rs`)
- [x] Scrollable `Insert block`, `Format & Color`, `Block actions`, per-page options, auto-focus IME — **Verified on emulator**
- [ ] Android SAF / Photo Picker JNI bridge, cross-block selection handles, drag-to-reorder blocks, Telugu/swipe/voice IME — **Not started**

## Phase 3 — Home, Tree, Search, Trash, History, Comments & Workspaces
- [x] Clean empty `""` default title, fresh-to-restore Trash flow + `am force-stop`, recursive Home tree, favorite reorder, `Dp(62.0)` Search/Inbox spacing — **Verified on emulator**
- [x] Privacy-safe search (locked/encrypted exclusion), upgraded Comments & History, local `Workspaces` CRUD, Help sheet — **Tested** (`phase3_workspace.rs`)
- [ ] Inline **Edit** in Comments UI, optional filename slug sync, debounce initial auto-snapshot, emulator tap-through for Comments/History/Workspaces — **Not started**

## Phase 4 — Databases (19 Properties, 11 Views, 1,000 Rows)
- [x] All 19 `PropertyType`s + backward-compatible `PropertyDef`/`DatabaseDef` schema — **Tested** (`phase4_databases.rs`)
- [x] Unified `resolve_property_value`/`display`, cross-DB `Relation` + 22 `RollupOp`s, `Formula` `#ERR:` safety, `Button` actions, `Automations`, `ColorRule`s, nested `FilterExpr`, cycle-safe sub-items, bulk ops, offline `parse_place_coords` — **Tested** (`phase4_databases.rs`)
- [x] Precomputed `filtered_sorted_indices` cached by `(db_id, db_rev, db_query)` + 1,000-row filter/sort/group/save/reload test (~30 ms) — **Tested** (`phase4_databases.rs`)
- [x] `Table` (virtualized + live footer totals), editable scrollable `Row Detail Peek`, dynamic `Board`, real `Calendar` grid, 2-col virtualized `Gallery`, 11-layout picker, scrollable `View settings`, Home `New database` entry, Home dock hidden on `Route::Database` — **Verified on emulator** (`p4-01`..`p4-07`)
- [x] Virtualized `List`, `Feed`, `Map` (offline canvas), `Timeline` (real date spans), `Chart` (dynamic), `Dashboard` (live KPIs), multi-property `Form`, real `Export CSV` to `exports/`, `Import CSV`, and management sheets (`Properties`, `Filters`, `Sort & group`, `Color rules`, `Automations`) — **Tested** / compiled (emulator tap-through pending)
- [ ] Inline `Rollup` / `Button` / `Number` format editors inside `properties_sheet`, `Board` drag-and-drop, 4+ col horizontal `Table` scroll, physical-phone 1,000-row scroll check — **Not started**

## Screens
- [x] S02 Create profile (Light & Dark), S03 Use case, S04 Tips — **Verified on emulator**
- [x] S06 Home Empty (Fresh), Light, Dark, S07 New menu (Page, Database, Chat), S08 Workspace menu — **Verified on emulator**
- [x] S09 Search, S10 Filters, S40 Assistant (off by default), S43 Inbox, S44 Settings (Light & Dark), Trash & Restore — **Verified on emulator**
- [x] S11 Page editor + auto-focus IME, S13 Insert block (34 types), S14 Format & Color, S15 Block actions, S20 Page actions — **Verified on emulator**
- [x] S29 Table, S30 Board, S31 Calendar, S33 Gallery, S36 Layout picker (11), S37 View settings, S39 Row Detail Peek — **Verified on emulator**
- [ ] S01 Splash (cold-start frame before mount) — **Not started**
- [ ] S21–S27 Icon, Cover, Move, Export, History, Comments — **In progress** (core **Tested**, emulator verification partial)
- [x] S28 Templates (19 offline templates + description search + custom template CRUD) — **Verified on emulator** (`p5-06-templates.png`)
- [ ] S32 List, S34 Timeline, S35 Chart, S38 Dashboard/Map/Feed/Form emulator tap-through — **Not started**
- [x] Tasks, Task detail sheet, Calendar day agenda, Inbox w/ notification permission banner & `New local reminder` sheet, Journal — **Verified on emulator** (`p5-01`..`p5-05`, `s43-inbox`)
- [x] Canvas, Mind map, Graph (Global/Local), Flashcards (SM-2 review), Tags manager, PDF notes (sidecar highlights/sticky/text search) — **Verified on emulator** (`p6-01`..`p6-07`); PDF bitmap rasterization & Canvas stylus ink capture **Not started**
- [ ] Files/Archive polish, Quick Capture — **In progress**

## Phases 5–9
- [x] Phase 5: Tasks, calendar agenda, Inbox, Journal — **Verified on emulator** (`v4.0.0-alpha.6`, `c2db14e`); `AlarmManager` + `BOOT_COMPLETED` receiver **Tested** & registration verified via `dumpsys` (real device reboot firing **Not verified on phone**); Templates **Tested** (screenshot pending)
- [x] Phase 6: Canvas, mind map, graph, flashcards, tags, PDF sidecars — **Tested** (`phase6_knowledge.rs`, 5/5) & **Verified on emulator** (`v4.0.0-alpha.7`, `9229aa3`; PDF bitmap rendering & Canvas touch ink capture **Not started**)
- [ ] Phase 7: Import, export, backup/restore, app lock, encryption UI — **Not started**
- [ ] Phase 8: Assistant streaming, tools, undo, 429/503 retry, cancel (mock server tests) — **Not started**
- [ ] Phase 9: Languages, TalkBack/AccessKit, widgets, sync, production signing, physical phone checklist — **Not started**

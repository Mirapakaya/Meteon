# Meteon 4.0 — Backlog

Status vocabulary: `Not started`, `In progress`, `Tested`, `Verified on emulator`, `Verified on phone`.

## Foundation & Build
- [x] Pure Rust + Tessera 4.0 Android app (`org.phireox.meteon`), zero React/TS/WebView/M3 widgets — **Verified on emulator**
- [x] All `src/components/` helpers converted to `#[tessera]` (`cargo tessera check` 0 warnings in CI) — **Tested**
- [x] 139 vendored Lucide SVGs + `icon_for_emoji()` fallback — **Verified on emulator**
- [x] 8 bundled OFL fonts (`Inter`, `Source Serif 4`, `JetBrains Mono`) — **Verified on emulator**
- [x] `ThemeMode::System` default + cold-start light/dark mode + dark-mode disabled button — **Verified on emulator**
- [x] CI `verify`, `android-apk` (`release_tag` + synced release notes), and API 35 `lavapipe` emulator checks green (`52061014089`) — **Tested**
- [ ] Copy production keystore secrets (`ANDROID_KEYSTORE*`) from `Mirapakaya/Meteon-3.0.0` — **Not started**
- [ ] Live dynamic `uiMode` dark-mode switch refresh without relaunch — **Not started**

## Phase 1 — Bugs 1–14, Store, Commands & Undo
- [x] Bugs 1–14 + command layer + undo history + debounced `SaveWorker` + `.meteon/journal.json` + corrupt backup guard — **Tested** (`phase1_bugs.rs`) & core flows **Verified on emulator**

## Phase 2 — Full Editor & Attachments
- [x] All 34 `BlockKind`s (`Heading4`, `ToggleHeading`, `Contents`, `Breadcrumb`, `Columns`, `Tabs`, `Diagram`, media, embeds, synced block, button, date) with Markdown + lossless JSON round-trips — **Tested** (`phase2_editor.rs`)
- [x] Fix Markdown table serialization blank lines — **Tested** (`phase2_editor.rs`)
- [x] Markdown block shortcuts (`#..####`, `-`, `1.`, `[]`, `[x]`, `>`, `"`, `---`, code, callout, equation) & inline `/`, `@`, `[[` trigger bar — **Tested** (`phase2_editor.rs`)
- [x] `Table` / `Tabs` / `Columns` editing controls + `Code` language/wrap/Clipboard JNI copy — **Tested**
- [x] `SyncedBlock` live propagation, `Unsync`, `"Source deleted"` state — **Tested** (`phase2_editor.rs`)
- [x] Live backlinks, ancestor breadcrumbs, `"Page deleted"` broken-link state — **Tested** (`phase2_editor.rs`)
- [x] Scrollable 34-block `Insert block` sheet (`S13`), `Format & Color` sheet (`S14`), `Block actions` sheet (`Duplicate`, `Copy link`, `Comment`, `Delete`, `Turn into`) — **Verified on emulator**
- [x] Per-page `font`, `small_text`, `full_width` options (persisted + locked guard) — **Verified on emulator** (`"font": "serif"` in `workspace.json`)
- [x] 2-frame post-attach `auto_focus` + Android soft keyboard + direct typing persistence across force-stop — **Verified on emulator** (`s11-new-page-ime.png`)
- [x] `KeyboardToolbar` right divider spacing + toast hidden behind open sheets — **Verified on emulator**
- [x] Content-hashed attachment store (`assets.rs`: SHA-256 dedupe, traversal guard, ref-safe delete) — **Tested** (`phase2_editor.rs`)
- [ ] Android SAF / Photo Picker JNI bridge for attachments — **Not started**
- [ ] Cross-block selection handles, drag-to-reorder blocks, and Telugu/swipe/voice IME checks — **Not started**

## Screens
- [x] S02 Create profile (Light & Dark), S03 Use case, S04 Tips — **Verified on emulator**
- [x] S06 Home Empty (Fresh), Light, Dark — **Verified on emulator**
- [x] S07 New menu, S08 Workspace menu, S09 Search, S10 Filters — **Verified on emulator**
- [x] S11 Page editor + auto-focus IME, S13 Insert block (34 types), S14 Format & Color, S15 Block actions, S20 Page actions — **Verified on emulator**
- [x] S40 Assistant (off by default), S43 Inbox, S44 Settings (Light & Dark) — **Verified on emulator**
- [ ] S01 Splash (cold-start frame before mount) — **Not started**
- [ ] S21–S28 Icon, Cover, Move, Export, History, Comments, Templates — **Not started**
- [ ] S29–S39 Databases (Table, Board, Calendar, Gallery, Layout picker, View settings, Row peek) — **Not started**
- [ ] S49 Tasks, Calendar, Journal, Canvas, Graph, Flashcards, Files/Archive/Trash, Quick Capture — **Not started**

## Phases 3–9
- [ ] Phase 3: Home (start new page title empty `""`), tree drag/reorder, search, trash/history/comments emulator verification — **Not started**
- [ ] Phase 4: Databases (all properties/views, 1,000-row smooth scroll) — **Not started**
- [ ] Phase 5: Tasks, calendar, reminders (`AlarmManager`), inbox, journal, templates — **Not started**
- [ ] Phase 6: Canvas, mind map, graph, flashcards, tags, PDF evaluation — **Not started**
- [ ] Phase 7: Import, export, backup/restore, app lock, encryption UI — **Not started**
- [ ] Phase 8: Assistant streaming, tools, undo, 429/503 retry, cancel (mock server tests) — **Not started**
- [ ] Phase 9: Languages, TalkBack/AccessKit, widgets, sync, production signing, physical phone checklist — **Not started**

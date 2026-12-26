# Meteon 4.0 Backlog

Allowed statuses: `Not started`, `In progress`, `Implemented (untested on device)`, `Verified on emulator`, `Verified on phone`.

## Section 5 — Immediate Fixes
- [x] `android:allowBackup="false"` & `data_extraction_rules.xml` — Implemented (untested on device)
- [x] `ThemeMode::System` reads Android night mode via JNI + matching window backgrounds — Implemented (untested on device)
- [x] System font-scale query (`system_font_scale()` + `sp()`) — Implemented (untested on device)
- [x] Motion & easing module (`src/motion.rs`, honors reduced motion) — Implemented (untested on device)
- [~] Connect `RichDoc` inline marks toolbar in `page.rs` — In progress (toolbar connected; unified multi-block canvas surface pending)
- [x] System back handler closes sheets/drawer/nav stack before exit — Implemented (untested on device)
- [x] Non-blocking async AI worker (`src/ai_worker.rs`) with cancel — Implemented (untested on device)
- [~] Export & backup outside app-private storage (JSON/HTML/ICS done; SAF picker JNI pending) — In progress

## Section 6 — Design System
- [x] Light/dark measured tokens (`#FAF8F6`/`#1F1F1F`, `#2783DE`/`#3C8FE0`, `#E56458`) — Implemented (untested on device)
- [ ] Bundle Inter, Serif, and Mono fonts + Lucide-style line icon set — Not started
- [ ] Shared component library (`sheet`, `grouped_list`, `segmented_control`, `toast with Undo`, `skeletons`) — In progress

## Section 8 & 9 — Core Screens & Features
- [~] Home (pills, Recents, Favorites, Private tree, starter opt-in) — Implemented (untested on device)
- [~] Search (offline fuzzy/phrase/tags/exclusions) — Implemented (untested on device)
- [~] Page Editor (block CRUD, slash sheet, inline B/I/U/S/Code, snapshot) — In progress
- [ ] Full unified rich-text editing surface with multi-block selection & drag handles — Not started
- [~] Databases: 19 property types, 22 rollups, formulas, nested AND/OR filters, automations, CSV import/export, 11 distinct layouts — Implemented (untested on device)
- [~] Tasks, recurrence, Calendar 42-cell month grid (`< >`), ICS export — Implemented (untested on device)
- [~] Journal & Inbox (local only) — Implemented (untested on device)
- [~] 19 Offline templates (zero meetings) — Implemented (untested on device)
- [~] Tags, Graph, Mind map, Flashcards SM-2 — Implemented (untested on device)
- [~] Canvas (pan/zoom, nodes, stroke undo/redo) — In progress (freehand GPU touch drawing pending)
- [ ] PDF binary viewer + annotation UI (`pdf_notes.rs` sidecar done) — In progress
- [ ] Android JNI: SAF picker, Photo Picker, Keystore, AlarmManager, Share Intent, Widgets — Not started
- [ ] Full 634-frame visual review (29 / 634 visually inspected; 605 remaining) — In progress
- [ ] Android emulator CI smoke run & screenshots (`emulator-smoke`) — In progress
- [ ] Release signing with owner's GitHub Secrets & upgrade test — Not started

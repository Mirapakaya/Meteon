# Meteon 4.0 Status

- **Branch:** `android-rust-rewrite`
- **Latest APK Release:** [`v4.0.0-alpha.7`](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.7) (`debug-signed-alpha`, `20,041,293` bytes, SHA-256 `0dbddea27af51b40bdfd8b7889544da32e2bd319c03a1ff36e6c9f70b393c920`)
- **Latest Code Commit:** `9229aa3` (Phase 6 feature `5b3c2b9`, `#[tessera]` `place_at` fix `e7b1eb4`, `knowledge::` route wiring `ba785ad`, Graph pill & Canvas polish `9229aa3`)
- **Latest CI Runs:** [`52106797219`](https://github.com/Mirapakaya/Meteon/actions/runs/52106797219) (all 3 jobs green, APK published, Canvas/Graph/Flashcards verified) · [`52100281667`](https://github.com/Mirapakaya/Meteon/actions/runs/52100281667) (Templates, Mind map, Tags, PDF notes verified)
- **Emulator Crash Log:** `0` bytes (`emulator-crash.txt` across API 35 runs)

## Completed Phases

- **Knowledge & Visual Tools (Phase 6):**
  - **Core (`meteon-core`):** upgraded `CanvasDoc` (card update/color/move/resize/duplicate/delete, edge dedupe & delete, bounds, stroke undo/redo, `Workspace.canvas` persistence), `MindMapDoc` (rename/color/depth/has_children, collapse/expand, subtree delete, Canvas export), `LinkGraph` (backlinks, outlinks, orphans, broken `[[links]]`, local neighbors, radial `layout_nodes`), `Flashcard` (SM-2 next-interval preview, deck list/filter, due counts), and `PdfAnnotationDoc` (`list_sidecars`, atomic `.meteon/pdf-notes/*.json` persistence, UTF-8 text search) (`Tested` — `phase6_knowledge.rs`, 5/5).
  - **UI (`src/screens/knowledge.rs`):** spatial **Canvas** (`+ Card`, `+ Sticky`, `Link`, `75%`/`100%`/`125%` zoom, pan/reset, orthogonal connectors, inset color bars, card edit/move/resize/duplicate/delete overlay sheet), **Mind map** (indented color branch tree, collapse chevrons, `+ Child`, `Export to Canvas`, branch edit/color/delete sheet), **Link Graph** (`Global`/`Local` toggle, radial pill layout with degree stats, unresolved `[[link]]` create button, pages list), **Flashcards** (due count, `Start review` → `Show answer` → SM-2 ratings w/ interval previews, deck chips, create/delete), **Tags** (search, count chips, global rename/delete, matching pages), and **PDF notes** (`Route::PdfNotes`, sidecar picker, highlights, sticky notes, searchable extracted text; honest note that bitmap PDF rendering is not bundled yet). (`Verified on emulator` across `p6-01`..`p6-07`).
  - **Pending Phase 5 screenshot closed:** `Templates` (`p5-06-templates.png`) captured and verified cleanly on API 35.
- **Tasks, Calendar, Native Reminders, Inbox, Journal & Templates (Phase 5):** `Tested` & `Verified on emulator` (`p5-01`..`p5-06`, `s43-inbox`; `ReminderReceiver` registration verified via `dumpsys`, real-phone reboot firing **Not verified on phone**).
- **Databases (Phase 4):** 19 property types, 22 rollup ops, 11 views, formulas, relations, automations, offline place parser, CSV export, 1,000-row scaling (`Tested` & core views `Verified on emulator`).
- **Workspace Core & Navigation (Phase 3):** empty default titles, Trash & Restore + `am force-stop`, recursive tree, Recents, favorite reorder, privacy-safe search, Comments/History, Workspaces CRUD (`Tested` & core flow `Verified on emulator`).
- **Full Block Editor & Attachments (Phase 2):** 34 block types, shortcuts/triggers, synced blocks, backlinks, Format & Color, Block actions, per-page options, IME, content-hashed attachments (`Tested` & core sheets `Verified on emulator`).
- **Foundation & Safety (Phase 1):** command layer, undo history, debounced `SaveWorker`, `.meteon/journal.json`, corrupt `workspace.json` guard, secrets separation, clean onboarding (`Tested` & `Verified on emulator`).

## Verification Matrix

- Host checks (`cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` **71/71**, `cargo tessera check` 0 errors): **Tested**.
- `crates/meteon-core/tests/phase6_knowledge.rs` (5/5): **Tested**.
- API 35 emulator screenshots (`v4.0.0-alpha.7`, `9229aa3` / `e7b1eb4`): `p5-06-templates.png`, `p6-01-canvas.png`, `p6-02-mindmap.png`, `p6-03-graph.png`, `p6-04-flashcards.png`, `p6-05-tags.png`, `p6-06-pdf-notes.png`, `p6-07-flashcards-review.png`: **Verified on emulator**.

## Still Broken / Open Gaps

- **PDF bitmap page rendering:** `PDF notes` supports atomic sidecar highlights, sticky notes, and searchable extracted page text; a pure-Rust PDF page rasterizer is **Not started** (noted honestly inside the UI).
- **Canvas freehand ink drawing:** `HandwritingStroke` model + undo/redo are **Tested** and persisted, while touch/stylus stroke capture on the Canvas board is **Not started**.
- **Interactive overlay captures:** `canvas_overlays` card sheet, `mindmap_overlays` branch sheet, `Tags` rename/delete inline form, and SM-2 rating button step after `Show answer` are **Tested** / wired in UI but not yet screenshotted on the emulator.
- **Physical device verification pending:** real Android phone reboot firing for `AlarmManager` + `BOOT_COMPLETED` reminders, Android 14+ exact-alarm toggle, notification shade icon, and top status-bar inset are **Not verified on phone**.
- **Known polish items:** hide bottom dock when the keyboard is open on `Journal`, fix `Papers/Local-First.pdf` chip pill shape on long filenames in `PDF notes`, remove unused legacy `tools::{canvas_screen, graph_screen, flashcards_screen}` stubs, and investigate `keyevent 4` double-pop on nested sheets.
- **Remaining phases (7–9):** import/export/backup/lock/encryption UI, assistant streaming/mock-server, languages/TalkBack/widgets/sync/final release.
- **Production signing:** copy `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`, and `ANDROID_KEY_ALIAS` from `Mirapakaya/Meteon-3.0.0` → `Mirapakaya/Meteon` Settings → Secrets → Actions (`debug-signed-alpha` until set).

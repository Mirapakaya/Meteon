# Meteon 4.0 (Android, Rust)

A private, offline-first workspace for notes, databases, tasks, journals, flashcards, and canvases — built in **Rust** with **Tessera 4.0** for Android (`org.phireox.meteon`).

- Plain Markdown files stored locally on device (no account, no cloud, no telemetry).
- Optional assistant (off by default, requires your own API key and explicit consent before sending notes).
- Legacy repository (read-only): [Mirapakaya/Meteon-3.0.0](https://github.com/Mirapakaya/Meteon-3.0.0).

## Download

Latest alpha build (`debug-signed-alpha` until production signing secrets are added to repository Actions secrets):

- Release: [v4.0.0-alpha.7](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.7)
- APK: `Meteon_4.0.0-alpha.7_arm64.apk` (`20,041,293` bytes)
- SHA-256: `0dbddea27af51b40bdfd8b7889544da32e2bd319c03a1ff36e6c9f70b393c920`
- CI runs: [52106797219](https://github.com/Mirapakaya/Meteon/actions/runs/52106797219) (`Rust checks & tests`, `Android APK (arm64)`, and `Emulator Verification (x86_64)` passed on API 35 + `lavapipe`) & [52100281667](https://github.com/Mirapakaya/Meteon/actions/runs/52100281667) (Templates, Mind map, Tags, and PDF notes captures)

## Screenshots (Android Emulator, API 35)

Captured from the pure Rust + Tessera 4.0 Android build using vendored Lucide SVG icons and bundled OFL fonts (`Inter`, `Source Serif 4`, `JetBrains Mono`). Onboarding, empty Home, fresh page typing (`FreshNote`), Trash, Restore, force-stop persistence, format/color, block actions, and page actions come from a clean fresh install; populated Home, databases (`Travel Log`), Search, Inbox, and block menu use the debug-only `.meteon/seed-debug` flag.

| Create Profile (Light) | Create Profile (Dark) | Home Empty (Fresh) |
|---|---|---|
| ![Create Profile](docs/visual/s02-create-profile.png) | ![Create Profile Dark](docs/visual/s02-create-profile-dark.png) | ![Home Empty](docs/visual/s06-home-clean.png) |

| Home (Light) | Home (Dark) | Fresh Page + IME |
|---|---|---|
| ![Home Light](docs/visual/s06-home-light.png) | ![Home Dark](docs/visual/s06-home-dark.png) | ![Fresh Page](docs/visual/p3-01-fresh-page.png) |

| After Move to Trash | Trash | Trash After Restore |
|---|---|---|
| ![After Trash](docs/visual/p3-02-after-trash.png) | ![Trash](docs/visual/p3-03-trash.png) | ![Trash After Restore](docs/visual/p3-04-trash-after-restore.png) |

| Database Table + Footer | Row Detail Peek | Database Board |
|---|---|---|
| ![DB Table](docs/visual/p4-01-db-table.png) | ![DB Row Peek](docs/visual/p4-02-db-row-peek.png) | ![DB Board](docs/visual/p4-03-db-board.png) |

| Database Calendar | Database Gallery | Database Layout Picker (11) |
|---|---|---|
| ![DB Calendar](docs/visual/p4-04-db-calendar.png) | ![DB Gallery](docs/visual/p4-05-db-gallery.png) | ![DB Layout Picker](docs/visual/p4-06-db-layout-picker.png) |

| Database View Settings | Tasks & Filters | Task Detail & Reminders |
|---|---|---|
| ![DB Settings](docs/visual/p4-07-db-settings.png) | ![Tasks](docs/visual/p5-01-tasks.png) | ![Task Detail](docs/visual/p5-02-task-detail.png) |

| Calendar Day Agenda | New Local Reminder Sheet | Journal |
|---|---|---|
| ![Calendar Agenda](docs/visual/p5-03-calendar-agenda.png) | ![New Local Reminder](docs/visual/p5-04-inbox-reminder.png) | ![Journal](docs/visual/p5-05-journal.png) |

| Offline Templates | Spatial Canvas | Mind Map |
|---|---|---|
| ![Templates](docs/visual/p5-06-templates.png) | ![Canvas](docs/visual/p6-01-canvas.png) | ![Mind Map](docs/visual/p6-02-mindmap.png) |

| Link Graph (Global / Local) | Flashcards & Decks | Flashcards Review (SM-2) |
|---|---|---|
| ![Graph](docs/visual/p6-03-graph.png) | ![Flashcards](docs/visual/p6-04-flashcards.png) | ![Flashcards Review](docs/visual/p6-07-flashcards-review.png) |

| Tags Manager | PDF Notes (Sidecar) | |
|---|---|---|
| ![Tags](docs/visual/p6-05-tags.png) | ![PDF Notes](docs/visual/p6-06-pdf-notes.png) | |

| Insert Block (34 Types) | Format & Color | Block Actions |
|---|---|---|
| ![Insert Block](docs/visual/s13-block-menu.png) | ![Format Color](docs/visual/s14-format-color.png) | ![Block Actions](docs/visual/s15-block-actions.png) |

| Page Actions (Per-Page Options) | Search | Search Filters |
|---|---|---|
| ![Page Actions](docs/visual/s20-page-actions.png) | ![Search](docs/visual/s09-search.png) | ![Search Filters](docs/visual/s10-search-filters.png) |

| Assistant (Off by Default) | Inbox & Permission Banner | Settings (Light) |
|---|---|---|
| ![Assistant](docs/visual/s40-assistant.png) | ![Inbox](docs/visual/s43-inbox.png) | ![Settings Light](docs/visual/s44-settings-light.png) |

| Settings (Dark) | New Menu (Page, DB, Chat) | Workspace Menu |
|---|---|---|
| ![Settings Dark](docs/visual/s44-settings-dark.png) | ![New Menu](docs/visual/s07-new-menu.png) | ![Workspace Menu](docs/visual/s08-workspace-menu.png) |


## Architecture

- `crates/meteon-core/` — document model, 34 block types, Markdown + lossless JSON round-trips, shortcuts & inline triggers, content-hashed attachment store (`assets.rs`), rich text, command layer, privacy-safe search, databases (19 property types, 22 rollup ops, 11 views, formulas, relations, automations, offline place parser), tasks, calendar, journal, canvas, mind map, graph, flashcards, encryption.
- `src/save_worker.rs` — debounced (500 ms) background save queue with atomic flush and error reporting.
- `src/design/` — linear sRGB light/dark tokens, typography scale, motion curves, embedded Lucide SVGs (`assets/icons/`), Meteon mark (`assets/brand/meteon-mark.svg`).
- `src/components/` — custom `#[tessera]` component kit (zero Material 3 widget appearances).
- `src/screens/` — onboarding, home, search, full block editor & sheets, virtualized databases & management sheets, assistant, inbox, settings, workspaces & tools.
- `src/platform/android.rs` — safe JNI helpers (`with_local_frame`, exception clearing, cached `getFilesDir`, `uiMode`, `fontScale`, `ClipboardManager`).

## Current Status

- **Phase 1** (Bugs 1–14, command layer, undo history, incremental saves, Trash safety, fresh-install onboarding): **Tested** & **Verified on emulator**.
- **Phase 2** (34 block types, shortcuts & triggers, tables/columns/tabs, synced blocks, backlinks, per-page options, attachments core, auto-focus IME): **Tested** & core flows **Verified on emulator**.
- **Phase 3** (Recursive Home tree, `last_opened_at` Recents, favorite reordering, clean empty page title, privacy-safe search, upgraded Comments & History, full Workspaces screen, Help sheet, fresh-to-restore flow): **Tested** & core fresh-to-restore flow **Verified on emulator**.
- **Phase 4** (Databases: all 19 property types, 22 rollups, formulas, relations, button actions, automations, color rules, real CSV import/export, all 11 virtualized views, 8 management sheets, editable row peek, 1,000-row smooth indexing): **Tested** (62/62 workspace tests passing; 1,000-row filter+sort+group+save+reload ~30 ms) & Table/Row Peek/Board/Calendar/Gallery/Layout Picker/View Settings **Verified on emulator** (API 35, zero crashes).
- See [docs/STATUS.md](docs/STATUS.md) and [docs/BACKLOG.md](docs/BACKLOG.md) for exact status and open gaps.

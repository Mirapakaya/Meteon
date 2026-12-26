# Meteon UI & Feature Parity (Evidence-Based Reset)

Statuses follow strict evidence rules — no feature is marked `Fully verified` until unit tests, persistence, Android runtime testing, and screenshot comparison all pass.

Allowed statuses:
`Not started` | `Core model implemented` | `UI partially implemented` | `UI implemented` | `Persistence verified` | `Unit tests passed` | `Integration tests passed` | `Android runtime tested` | `Screenshot comparison completed` | `Fully verified`

| Feature Area | Core / Engine | Persistence | UI | Tests | Android Runtime | Screenshot Diff | Status |
|---|---|---|---|---|---|---|---|
| Repository split (`Meteon-3.0.0` + `Meteon`) | Done | N/A | N/A | Verified | N/A | N/A | Verified |
| Vault loading & atomic `workspace.json` + `.md` | `repository.rs` | Yes | Wired | Integration test passed | Pending | Pending | Integration tests passed |
| Legacy vault discovery & SHA-256 migration | `migration.rs` | Yes | `vault_manager_screen` | Unit test passed | Pending | Pending | Unit tests passed |
| Real system clock & Gregorian calendar math | `clock.rs` | N/A | Wired | Unit tests passed | Pending | Pending | Unit tests passed |
| Rich-text inline spans & selection model | `rich_text.rs` | Model ready | Pending swap from per-block `text_field` | Unit tests passed | Pending | Pending | Core model implemented |
| Page editor (block CRUD, slash sheet, undo/redo) | `editor.rs` | Yes | `page.rs` | Unit test passed | Pending | Pending | UI partially implemented |
| Page actions sheet (3-up font picker, duplicate, lock) | `model.rs` | Yes | Wired | Pending | Pending | Pending | UI partially implemented |
| Threaded local comments | `comments.rs` | Model ready | Partial | Unit test passed | Pending | Pending | Core model implemented |
| Database engine (19 types, 22 rollups, formula, CSV) | `database.rs`, `formula.rs` | Yes | `databases.rs` | Unit tests passed | Pending | Pending | Unit tests passed |
| Nested AND/OR filters, automations, color rules | `database.rs` | Yes | Pending builder UI | Unit test passed | Pending | Pending | Core model implemented |
| 11 distinct database view renderers | `database.rs` | Yes | `databases.rs` | Build verified | Pending | Pending | UI partially implemented |
| Tasks, recurrence, dependencies | `tasks.rs` | Yes | `workspace_views.rs` | Unit tests passed | Pending | Pending | Unit tests passed |
| Calendar (Day/Week/Month grid) | `clock.rs`, `tasks.rs` | Yes | `workspace_views.rs` | Unit test passed | Pending | Pending | UI partially implemented |
| Journal & Inbox | `model.rs` | Yes | `workspace_views.rs` | Build verified | Pending | Pending | UI partially implemented |
| 19 Offline templates (zero meetings) | `templates.rs` | Yes | `workspace_views.rs` | Unit test passed | Pending | Pending | Unit tests passed |
| Search, tags, wiki-links, graph | `search.rs`, `graph.rs` | Yes | `extra_views.rs`, `workspace_views.rs` | Unit tests passed | Pending | Pending | UI partially implemented |
| Canvas + handwriting strokes + undo/redo | `canvas.rs` | Yes | List/controls (spatial drag pending) | Unit tests passed | Pending | Pending | Core model implemented |
| Mind maps (tree, collapse, layout, Canvas export) | `mindmap.rs` | Yes | `extra_views.rs` | Unit test passed | Pending | Pending | Unit tests passed |
| Flashcards (SM-2) | `flashcards.rs` | Yes | `workspace_views.rs` | Unit test passed | Pending | Pending | Unit tests passed |
| Import / Export (HTML, CSV, JSON backup) | `portability.rs`, `storage.rs` | Yes | `extra_views.rs` | Unit tests passed | Pending | Pending | Unit tests passed |
| PDF viewer & annotations | Not started | No | No | None | Pending | Pending | Not started |
| Optional AI (consent, retry, key redaction, HTTPS) | `assistant.rs`, `ai_client.rs` | Yes | `assistant.rs` | Unit tests passed | Pending | Pending | Core + HTTPS client wired |
| Android JNI (SAF, Photo Picker, Keystore, Alarms, Share) | `platform/android.rs` | `getFilesDir` only | Honest readout | N/A | Pending | N/A | Pending JNI bindings |
| Accessibility (TalkBack) | Upstream Tessera gap | N/A | Semantic labels | N/A | Pending | N/A | Blocked upstream |
| i18n (EN/ES/PT/RU) | `i18n.rs` | Yes | Drawer + Settings | Build verified | Pending | Pending | UI partially implemented |

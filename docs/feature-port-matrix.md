# Meteon Feature & Test Port Matrix

Audited against legacy `Mirapakaya/Meteon-3.0.0` (`main` @ `1f2e810`): **115 test files**, **61 core modules**, **6 storage modules**, **235 app modules**, **16 Rust backend modules**.

| # | Legacy Test File | Target Rust Module | Status | Notes |
|---|---|---|---|---|
| 1 | `src/app/actions.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 2 | `src/app/assistant/FloatingAgentChat.test.ts` | `crates/meteon-core/src/assistant.rs` | Porting | Optional consent-gated AI providers & local conversation store |
| 3 | `src/app/assistant/ModelPicker.test.ts` | `crates/meteon-core/src/assistant.rs` | Porting | Optional consent-gated AI providers & local conversation store |
| 4 | `src/app/assistant/acp.test.ts` | `crates/meteon-core/src/assistant.rs` | Porting | Optional consent-gated AI providers & local conversation store |
| 5 | `src/app/assistant/chat.test.ts` | `crates/meteon-core/src/assistant.rs` | Porting | Optional consent-gated AI providers & local conversation store |
| 6 | `src/app/assistant/extendedTools.test.ts` | `crates/meteon-core/src/assistant.rs` | Porting | Optional consent-gated AI providers & local conversation store |
| 7 | `src/app/assistant/retry.test.ts` | `crates/meteon-core/src/assistant.rs` | Porting | Optional consent-gated AI providers & local conversation store |
| 8 | `src/app/assistant/rules.test.ts` | `crates/meteon-core/src/assistant.rs` | Porting | Optional consent-gated AI providers & local conversation store |
| 9 | `src/app/assistant/tools.test.ts` | `crates/meteon-core/src/assistant.rs` | Porting | Optional consent-gated AI providers & local conversation store |
| 10 | `src/app/assistant/webSearch.test.ts` | `crates/meteon-core/src/search.rs` | Porting | Offline fuzzy/phrase/tag/exclusion search, wiki-links & graph |
| 11 | `src/app/calendarReminders.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 12 | `src/app/canvasImage.test.ts` | `crates/meteon-core/src/canvas.rs` | Porting | JSON Canvas 1.0 + mind map tree & auto-layout |
| 13 | `src/app/components/EmojiPicker.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 14 | `src/app/components/HistoryDialog.test.ts` | `crates/meteon-core/src/storage.rs` | Porting | Real vault scan, persistence, backup, restore & AES-256-GCM |
| 15 | `src/app/components/Menu.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 16 | `src/app/components/NewVaultDialog.test.ts` | `crates/meteon-core/src/storage.rs` | Porting | Real vault scan, persistence, backup, restore & AES-256-GCM |
| 17 | `src/app/components/NotificationsView.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 18 | `src/app/components/ReminderOffsets.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 19 | `src/app/components/Sheet.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 20 | `src/app/components/TasksCalendar.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 21 | `src/app/components/database/BulkEdit.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 22 | `src/app/components/database/ChartView.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 23 | `src/app/components/database/CsvDialog.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 24 | `src/app/components/database/Grouped.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 25 | `src/app/components/database/MapFeed.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 26 | `src/app/components/database/PlaceInput.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 27 | `src/app/components/database/PropertyValue.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 28 | `src/app/components/database/automationDraft.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 29 | `src/app/components/database/buttonDraft.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 30 | `src/app/components/database/contactProperty.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 31 | `src/app/components/database/formulaCheck.test.ts` | `crates/meteon-core/src/formula.rs` | Porting | Full formula AST, functions, dates, strings, booleans |
| 32 | `src/app/components/database/relations.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 33 | `src/app/components/database/views.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 34 | `src/app/components/menuGroup.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 35 | `src/app/editor/crop.test.ts` | `crates/meteon-core/src/editor.rs` | Porting | Block CRUD, inline marks, slash commands, undo/redo |
| 36 | `src/app/editor/editor.test.ts` | `crates/meteon-core/src/editor.rs` | Porting | Block CRUD, inline marks, slash commands, undo/redo |
| 37 | `src/app/editor/find.test.ts` | `crates/meteon-core/src/editor.rs` | Porting | Block CRUD, inline marks, slash commands, undo/redo |
| 38 | `src/app/editor/listMedia.test.ts` | `crates/meteon-core/src/editor.rs` | Porting | Block CRUD, inline marks, slash commands, undo/redo |
| 39 | `src/app/editor/media.test.ts` | `crates/meteon-core/src/editor.rs` | Porting | Block CRUD, inline marks, slash commands, undo/redo |
| 40 | `src/app/editor/paste.test.ts` | `crates/meteon-core/src/editor.rs` | Porting | Block CRUD, inline marks, slash commands, undo/redo |
| 41 | `src/app/editor/siteIcons.test.ts` | `crates/meteon-core/src/editor.rs` | Porting | Block CRUD, inline marks, slash commands, undo/redo |
| 42 | `src/app/editor/textDirection.test.ts` | `crates/meteon-core/src/editor.rs` | Porting | Block CRUD, inline marks, slash commands, undo/redo |
| 43 | `src/app/formulaAlerts.test.ts` | `crates/meteon-core/src/formula.rs` | Porting | Full formula AST, functions, dates, strings, booleans |
| 44 | `src/app/htmlImport.test.ts` | `crates/meteon-core/src/portability.rs` | Porting | Local MD/CSV/JSON/HTML/PDF/ZIP import & export |
| 45 | `src/app/i18n/i18n.test.ts` | `src/i18n.rs` | Porting | EN/ES/PT/RU localization catalog |
| 46 | `src/app/importFiles.test.ts` | `crates/meteon-core/src/portability.rs` | Porting | Local MD/CSV/JSON/HTML/PDF/ZIP import & export |
| 47 | `src/app/importJob.test.ts` | `crates/meteon-core/src/portability.rs` | Porting | Local MD/CSV/JSON/HTML/PDF/ZIP import & export |
| 48 | `src/app/mathExport.test.ts` | `crates/meteon-core/src/portability.rs` | Porting | Local MD/CSV/JSON/HTML/PDF/ZIP import & export |
| 49 | `src/app/openRow.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 50 | `src/app/platform/breakpoints.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 51 | `src/app/platform/preferences.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 52 | `src/app/platform/startupTheme.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 53 | `src/app/platform/tauri.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 54 | `src/app/platform/vaultStorage.test.ts` | `crates/meteon-core/src/storage.rs` | Porting | Real vault scan, persistence, backup, restore & AES-256-GCM |
| 55 | `src/app/plugins/docs.test.ts` | `crates/meteon-core/src/portability.rs` | Porting | Local MD/CSV/JSON/HTML/PDF/ZIP import & export |
| 56 | `src/app/plugins/files.test.ts` | `crates/meteon-core/src/portability.rs` | Porting | Local MD/CSV/JSON/HTML/PDF/ZIP import & export |
| 57 | `src/app/propertyReminders.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 58 | `src/app/recentActions.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 59 | `src/app/reminders.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 60 | `src/app/router.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 61 | `src/app/rowUndo.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 62 | `src/app/sidebarSections.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 63 | `src/app/ui.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 64 | `src/app/zones.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 65 | `src/core/anchors.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 66 | `src/core/automations.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 67 | `src/core/backRelations.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 68 | `src/core/bases.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 69 | `src/core/builtinTemplates.test.ts` | `crates/meteon-core/src/templates.rs` | Porting | Offline bundled & custom templates (zero meetings) |
| 70 | `src/core/buttons.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 71 | `src/core/canvas.test.ts` | `crates/meteon-core/src/canvas.rs` | Porting | JSON Canvas 1.0 + mind map tree & auto-layout |
| 72 | `src/core/charts.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 73 | `src/core/colorRules.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 74 | `src/core/columns.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 75 | `src/core/commands.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 76 | `src/core/comments.test.ts` | `crates/meteon-core/src/comments.rs` | Porting | Local threaded comments, quotes, resolve/reopen |
| 77 | `src/core/contact.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 78 | `src/core/csvMerge.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 79 | `src/core/dates.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 80 | `src/core/dependencies.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 81 | `src/core/docx.test.ts` | `crates/meteon-core/src/portability.rs` | Porting | Local MD/CSV/JSON/HTML/PDF/ZIP import & export |
| 82 | `src/core/features.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 83 | `src/core/formula.test.ts` | `crates/meteon-core/src/formula.rs` | Porting | Full formula AST, functions, dates, strings, booleans |
| 84 | `src/core/grouping.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 85 | `src/core/hierarchy.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 86 | `src/core/ics.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 87 | `src/core/icsReminders.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 88 | `src/core/journal.test.ts` | `crates/meteon-core/src/journal.rs` | Porting | Real local-date daily notes persisted as Markdown |
| 89 | `src/core/markdown/markdown.test.ts` | `crates/meteon-core/src/markdown.rs` | Porting | Full Markdown & unknown YAML frontmatter preservation |
| 90 | `src/core/mindmap.test.ts` | `crates/meteon-core/src/canvas.rs` | Porting | JSON Canvas 1.0 + mind map tree & auto-layout |
| 91 | `src/core/notifications.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 92 | `src/core/numberFormat.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 93 | `src/core/organize.test.ts` | `crates/meteon-core/src/search.rs` | Porting | Offline fuzzy/phrase/tag/exclusion search, wiki-links & graph |
| 94 | `src/core/pdfNote.test.ts` | `crates/meteon-core/src/portability.rs` | Porting | Local MD/CSV/JSON/HTML/PDF/ZIP import & export |
| 95 | `src/core/pdfText.test.ts` | `crates/meteon-core/src/portability.rs` | Porting | Local MD/CSV/JSON/HTML/PDF/ZIP import & export |
| 96 | `src/core/place.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 97 | `src/core/recurring.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 98 | `src/core/repeat.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 99 | `src/core/rollup.test.ts` | `crates/meteon-core/src/database.rs` | Porting | All 22 rollup aggregations |
| 100 | `src/core/rowTimes.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 101 | `src/core/site.test.ts` | `—` | Excluded | Cloud/sync/site/MCP excluded per offline-first Android-only scope |
| 102 | `src/core/sources.test.ts` | `crates/meteon-core/` | Port queued | Classify and port behavioral coverage |
| 103 | `src/core/status.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 104 | `src/core/tasks.test.ts` | `crates/meteon-core/src/tasks.rs` | Porting | Real system-time recurrence, reminders, inbox & calendar |
| 105 | `src/core/templates.test.ts` | `crates/meteon-core/src/templates.rs` | Porting | Offline bundled & custom templates (zero meetings) |
| 106 | `src/core/uniqueId.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 107 | `src/core/vault/frontmatter.test.ts` | `crates/meteon-core/src/markdown.rs` | Porting | Full Markdown & unknown YAML frontmatter preservation |
| 108 | `src/core/vault/plan.test.ts` | `crates/meteon-core/src/storage.rs` | Porting | Real vault scan, persistence, backup, restore & AES-256-GCM |
| 109 | `src/core/workspace.test.ts` | `crates/meteon-core/src/storage.rs` | Porting | Real vault scan, persistence, backup, restore & AES-256-GCM |
| 110 | `src/mcp/mcp.test.ts` | `—` | Excluded | Cloud/sync/site/MCP excluded per offline-first Android-only scope |
| 111 | `src/storage/csvImport.test.ts` | `crates/meteon-core/src/database.rs` | Porting | Full database property/filter/sort/group/CSV/automation engine |
| 112 | `src/storage/frontmatter.test.ts` | `crates/meteon-core/src/markdown.rs` | Porting | Full Markdown & unknown YAML frontmatter preservation |
| 113 | `src/storage/history.test.ts` | `crates/meteon-core/src/storage.rs` | Porting | Real vault scan, persistence, backup, restore & AES-256-GCM |
| 114 | `src/storage/storage.test.ts` | `crates/meteon-core/src/storage.rs` | Porting | Real vault scan, persistence, backup, restore & AES-256-GCM |
| 115 | `src/storage/vault.test.ts` | `crates/meteon-core/src/storage.rs` | Porting | Real vault scan, persistence, backup, restore & AES-256-GCM |

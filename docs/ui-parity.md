# Meteon UI Parity Checklist

Every route, screen, view, dialog, menu, setting, command, and shortcut present at `pre-redesign-2.5.3` (`e88f120`). Nothing listed here may disappear.

## Routes & Core Screens
- [x] `home` (`Home.tsx`) — workspace header, recents, favourites, tasks/journal/views links, page tree
- [x] `page` (`PageView.tsx`, `PageEditor.tsx`) — cover, icon, title, properties, rich block editor, block handle `+`, slash menu, columns, synced blocks, comments, find bar, lightbox, crop dialog, source editor
- [x] `tasks` (`TasksCalendar.tsx`, `TaskDetails.tsx`, `RepeatBar.tsx`, `ReminderOffsets.tsx`)
- [x] `notifications` / **Inbox** (`NotificationsView.tsx`) — unread notifications & reminders
- [x] `journal` (`JournalView.tsx`, `DailyNav.tsx`, `MonthPicker.tsx`)
- [x] `templates` (`TemplatesView.tsx`, `TemplateDialog.tsx`)
- [x] `trash` (`Views.tsx`)
- [x] `archive` (`Views.tsx`)
- [x] `files` (`FilesView.tsx`)
- [x] `tags` & `tag` (`TagsView.tsx`, `TagColorMenu.tsx`)
- [x] `graph` (`GraphView.tsx`) — global & local graph with filters/groups
- [x] `review` (`ReviewView.tsx`) — spaced repetition flashcards
- [x] `search` (`SearchView.tsx`, `SearchPicker.tsx`)
- [x] `agent` (`AgentClientView.tsx`) — ACP agent view

## Database Views & Tools
- [x] Table, Board, Calendar, List, Gallery, Timeline, Chart, Form, Dashboard
- [x] New: **Map** (offline SVG coordinate plot, zero tile/network requests) & **Feed**
- [x] Properties, FilterRuleEditor, Sorts, Grouping (`Grouped.tsx`), SubItems, RollupOptions, RelationOptions, FormulaWords, ColorRules, ButtonEditor, AutomationsPanel, BulkEdit, CsvDialog, DatabaseDescription, DatabaseSettings (`openIn`: page / side / center), RowLayout, DateProperty, FilesProperty, PlaceInput, EmbeddedDatabase

## Canvas & Visual Tools
- [x] Infinite Canvas (`CanvasView.tsx`, `CanvasParts.tsx`, `EmbeddedCanvas.tsx`)
- [x] Mind Map (`MindMapView.tsx`)
- [x] Handwriting (paper modes)

## Chrome, Overlays & Dialogs
- [x] Sidebar (`Sidebar.tsx`), TabBar (`TabBar.tsx`), TopBar (`TopBar.tsx`), Peek (`Peek.tsx`), MobileNav (`MobileNav.tsx`)
- [x] CommandPalette (`CommandPalette.tsx`), Menu (`Menu.tsx`), Popover (`Popover.tsx`), Select (`Select.tsx`), Sheet (`Sheet.tsx`)
- [x] Dialogs: `settings`, `shortcuts`, `welcome`, `newVault`, `move`, `history`, `icon`, `emoji`, `source`, `math`, `template`, `encrypt`, `pair`, `capture`, `sessionManager`, `csv`, `import`
- [x] VaultChooser (`VaultChooser.tsx`), QuickCaptureWindow (`QuickCaptureWindow.tsx`), ErrorBoundary (`ErrorBoundary.tsx`)

## Assistant & Agent Panels
- [x] `AssistantPanel.tsx` — built-in chat, allow-listed actions, genuine undo, >20 confirmation, retry/switch model/copy details, consent prompt
- [x] `ModelPicker.tsx` — searchable, Free/Paid/Tools/Vision/Reasoning/Long context/Local/Favourites with counts
- [x] `MemorySettings.tsx` — on-device memory outside vault (view/edit/delete/pause/clear)
- [x] `AssistantSettings.tsx`, `AcpSettings.tsx`, `AgentClientView.tsx`, `EmbeddedAgentBlock.tsx`, `FloatingAgentChat.tsx`, `SessionManagerModal.tsx`

## Settings Sections
- [x] Appearance (theme, palette, accent, font, width, text scale, colorful icons)
- [x] Editor / Language (`LanguageSettings.tsx`) / Sync (`SyncSettings.tsx`) / Plugins (`PluginSettings.tsx`) / Assistant / Vault / About (Source code row removed per user preference)

## Commands & Keyboard Shortcuts
- [x] Tabs: `tab.new`, `tab.close`, `tab.duplicate`, `tab.reopen`, `tab.closeOthers`
- [x] Navigation: `go.back`, `go.forward`, `go.home`, `go.journal`, `go.tasks`, `go.trash`, `go.archive`, `go.notifications`, `go.templates`, `go.graph`, `go.review`, `go.tags`, `daily.today`, `page.localGraph`, `search`, `search.all`, `page.find`, `page.history`
- [x] Split panes: `view.split`, `view.swapSplit`, `view.closeSplit`
- [x] Pages: `page.new`, `page.newSubpage`, `page.newDatabase`, `page.newCanvas`, `page.newMindMap`, `page.newHandwriting`, `page.fromTemplate`, `page.favorite`, `page.archive`, `page.move`, `page.duplicate`, `page.exportMarkdown`, `page.exportPdf`, `page.trash`, `page.publish`
- [x] Vault & Data: `vault.open`, `vault.reveal`, `capture`, `data.importMarkdown`, `data.exportAll`, `data.publish`, `data.backup`, `data.restore`
- [x] View: `view.sidebar`, `view.reading`, `view.focus`, `view.fullscreen`, `view.theme`, `view.settings`, `view.shortcuts`
- [x] Assistant / ACP: `assistant.toggle`, `acp.newChat`, `acp.newChatInDir`, `acp.sessionManager`, `acp.toggleFloating`, `acp.exportChat`, `acp.approvePermission`, `acp.rejectPermission`

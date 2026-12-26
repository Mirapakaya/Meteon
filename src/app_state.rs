use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use meteon_core::{
    AppLanguage, AppPreferences, HomeSection, LocalComment, NotificationItem, PageId, PageKind,
    PageMeta, PageSnapshot, Route, SettingsTab, ThemeMode,
    assistant::{
        AiProvider, AssistantMessage, AssistantState, ProviderConfig, build_consent_preview,
        can_share_page_with_ai,
    },
    canvas::CanvasDoc,
    clock::{now_unix, parse_iso_date, today_iso, unix_to_ymd},
    database::{DatabaseDef, DatabaseRow, PropValue, sample_travel_database},
    editor::{Block, BlockDoc, BlockKind, EditorHistory},
    flashcards::{Flashcard, ReviewRating},
    markdown::serialize_blocks_markdown,
    migration::{DiscoveredVault, discover_legacy_vaults, migrate_vault_safe},
    mindmap::MindMapDoc,
    repository::{
        VaultRegistry, WorkspaceSnapshot, load_registry, load_workspace, save_registry,
        save_workspace,
    },
    storage::{atomic_write_bytes, build_backup},
    tasks::{CalendarViewMode, Priority, Recurrence, TaskItem},
    templates::{BuiltinTemplate, CustomTemplate, TemplateCategory, builtin_templates},
};
use uuid::Uuid;

#[allow(dead_code)]
#[derive(Clone)]
pub struct AppState {
    pub config_dir: PathBuf,
    pub vault_dir: PathBuf,
    pub registry: VaultRegistry,
    pub discovered_vaults: Vec<DiscoveredVault>,
    pub prefs: AppPreferences,
    pub route: Route,
    pub nav_stack: Vec<Route>,
    pub drawer_open: bool,
    pub slash_sheet_open: bool,
    pub home_customize_open: bool,
    pub assistant_open: bool,
    pub toast: Option<String>,
    pub pages: Vec<PageMeta>,
    pub docs: BTreeMap<PageId, BlockDoc>,
    pub histories: BTreeMap<PageId, EditorHistory>,
    pub snapshots: BTreeMap<PageId, Vec<PageSnapshot>>,
    pub databases: Vec<DatabaseDef>,
    pub tasks: Vec<TaskItem>,
    pub calendar_mode: CalendarViewMode,
    pub calendar_year: i32,
    pub calendar_month: u32,
    pub calendar_selected_date: String,
    pub notifications: Vec<NotificationItem>,
    pub canvas_doc: CanvasDoc,
    pub canvas_pan_x: f32,
    pub canvas_pan_y: f32,
    pub canvas_zoom: f32,
    pub selected_canvas_node: Option<String>,
    pub canvas_new_text: String,
    pub mindmaps: Vec<MindMapDoc>,
    pub mindmap_new_text: String,
    pub flashcards: Vec<Flashcard>,
    pub flashcard_deck_filter: Option<String>,
    pub flashcard_new_q: String,
    pub flashcard_new_a: String,
    pub review_revealed: bool,
    pub custom_templates: Vec<CustomTemplate>,
    pub assistant: AssistantState,
    pub selected_ai_provider: AiProvider,
    pub ai_key_draft: String,
    pub ai_model_draft: String,
    pub search_query: String,
    pub template_query: String,
    pub template_category: Option<TemplateCategory>,
    pub preview_template_id: Option<&'static str>,
    pub db_query: String,
    pub db_new_row_title: String,
    pub db_form_status: String,
    pub selected_db_row: Option<String>,
    pub journal_date: String,
    pub journal_query: String,
    pub slash_query: String,
    pub focused_block_index: Option<usize>,
    pub new_task_text: String,
    pub new_page_comment: String,
    pub quick_capture_text: String,
    pub quick_capture_to_journal: bool,
    pub assistant_draft: String,
    pub assistant_in_flight: bool,
    pub assistant_last_prompt: String,
    pub ai_worker: Option<Arc<Mutex<crate::ai_worker::AiWorker>>>,
    pub graph_global: bool,
    pub vault_new_name: String,
    pub status_message: String,
    pub is_first_launch_empty: bool,
    pub onboarding_complete: bool,
    pub onboarding_step: u8,
    pub onboarding_name_error: bool,
    pub onboarding_use_case: usize,
    pub preparing_overlay: bool,
    pub show_gallery: bool,
    pub home_recents_open: bool,
    pub home_favorites_open: bool,
    pub home_private_open: bool,
    pub home_tools_open: bool,
    pub home_sort_manual: bool,
    pub home_sort_menu_open: bool,
    pub new_menu_open: bool,
    pub workspace_menu_open: bool,
    pub workspaces_sheet_open: bool,
    pub help_sheet_open: bool,
    pub search_sort: usize,
    pub search_title_only: bool,
    pub search_filters_open: bool,
    pub page_toolbar_open: bool,
    pub block_menu_open: bool,
    pub page_format_open: bool,
    pub page_actions_open: bool,
    pub icon_picker_open: bool,
    pub cover_picker_open: bool,
    pub move_sheet_open: bool,
    pub export_sheet_open: bool,
    pub history_sheet_open: bool,
    pub comments_sheet_open: bool,
    pub db_layout_picker_open: bool,
    pub db_view_settings_open: bool,
    pub db_search_open: bool,
    pub inbox_filter: usize,
    pub inbox_filter_open: bool,
    pub chats_sheet_open: bool,
    pub local_chats: Vec<String>,
    pub assistant_persona_name: String,
    pub expanded_tree_ids: Vec<String>,
}

#[allow(dead_code)]
impl AppState {
    /// Load the real persisted vault from disk. Never injects fake sample data on existing vaults.
    pub fn load_or_init() -> Self {
        let config_dir = crate::platform::android::app_config_dir();
        let mut registry = load_registry(&config_dir);
        let vault_dir = registry
            .active_vault
            .clone()
            .filter(|p| p.is_dir())
            .unwrap_or_else(crate::platform::android::default_vault_dir);
        if registry.active_vault.is_none() {
            registry.active_vault = Some(vault_dir.clone());
            if !registry.recent_vaults.contains(&vault_dir) {
                registry.recent_vaults.push(vault_dir.clone());
            }
            let _ = save_registry(&config_dir, &registry);
        }

        let (snap, docs, existed) = load_workspace(&vault_dir);
        let discovered_vaults =
            discover_legacy_vaults(&crate::platform::android::legacy_vault_candidates());
        let today = today_iso();
        let (cy, cm, _) = parse_iso_date(&today).unwrap_or_else(|| {
            let (y, m, d) = unix_to_ymd(now_unix());
            (y, m, d)
        });

        let mut histories = BTreeMap::new();
        for p in &snap.pages {
            histories.insert(p.id.clone(), EditorHistory::new(64));
        }

        let is_first_launch_empty =
            !existed && snap.pages.is_empty() && snap.databases.is_empty() && snap.tasks.is_empty();

        let mut state = Self {
            config_dir,
            vault_dir,
            registry,
            discovered_vaults,
            prefs: snap.prefs,
            route: Route::Home,
            nav_stack: Vec::new(),
            drawer_open: false,
            slash_sheet_open: false,
            home_customize_open: false,
            assistant_open: false,
            toast: None,
            pages: snap.pages,
            docs,
            histories,
            snapshots: snap.snapshots,
            databases: snap.databases,
            tasks: snap.tasks,
            calendar_mode: CalendarViewMode::Month,
            calendar_year: cy,
            calendar_month: cm,
            calendar_selected_date: today.clone(),
            notifications: snap.notifications,
            canvas_doc: snap.canvas_doc,
            canvas_pan_x: 0.0,
            canvas_pan_y: 0.0,
            canvas_zoom: 1.0,
            selected_canvas_node: None,
            canvas_new_text: String::new(),
            mindmaps: snap.mindmaps,
            mindmap_new_text: String::new(),
            flashcards: snap.flashcards,
            flashcard_deck_filter: None,
            flashcard_new_q: String::new(),
            flashcard_new_a: String::new(),
            review_revealed: false,
            custom_templates: snap.custom_templates,
            assistant: snap.assistant,
            selected_ai_provider: AiProvider::OpenRouter,
            ai_key_draft: String::new(),
            ai_model_draft: String::new(),
            search_query: String::new(),
            template_query: String::new(),
            template_category: None,
            preview_template_id: None,
            db_query: String::new(),
            db_new_row_title: String::new(),
            db_form_status: "Planned".into(),
            selected_db_row: None,
            journal_date: today,
            journal_query: String::new(),
            slash_query: String::new(),
            focused_block_index: Some(0),
            new_task_text: String::new(),
            new_page_comment: String::new(),
            quick_capture_text: String::new(),
            quick_capture_to_journal: true,
            assistant_draft: String::new(),
            assistant_in_flight: false,
            assistant_last_prompt: String::new(),
            ai_worker: None,
            graph_global: true,
            vault_new_name: String::new(),
            status_message: "Saved locally".into(),
            is_first_launch_empty,
            onboarding_complete: true,
            onboarding_step: 0,
            onboarding_name_error: false,
            onboarding_use_case: 1,
            preparing_overlay: false,
            show_gallery: false,
            home_recents_open: true,
            home_favorites_open: true,
            home_private_open: true,
            home_tools_open: true,
            home_sort_manual: true,
            home_sort_menu_open: false,
            new_menu_open: false,
            workspace_menu_open: false,
            workspaces_sheet_open: false,
            help_sheet_open: false,
            search_sort: 0,
            search_title_only: false,
            search_filters_open: false,
            page_toolbar_open: true,
            block_menu_open: false,
            page_format_open: false,
            page_actions_open: false,
            icon_picker_open: false,
            cover_picker_open: false,
            move_sheet_open: false,
            export_sheet_open: false,
            history_sheet_open: false,
            comments_sheet_open: false,
            db_layout_picker_open: false,
            db_view_settings_open: false,
            db_search_open: false,
            inbox_filter: 0,
            inbox_filter_open: false,
            chats_sheet_open: false,
            local_chats: Vec::new(),
            assistant_persona_name: "Assistant".into(),
            expanded_tree_ids: Vec::new(),
        };
        if state.mindmaps.is_empty() {
            state
                .mindmaps
                .push(MindMapDoc::new("mm-default".into(), "Ideas".into()));
        }
        #[cfg(debug_assertions)]
        if state.pages.is_empty() {
            state.seed_debug_vault();
        }
        state
    }

    /// Optional starter content imported ONLY when the user explicitly clicks it on first launch.
    pub fn import_starter_workspace(&mut self) {
        let now = now_unix();
        let today = today_iso();
        let p_id = format!("p-{}", Uuid::new_v4());
        let page = PageMeta {
            id: p_id.clone(),
            parent_id: None,
            title: "Getting Started".into(),
            icon: Some("✦".into()),
            cover: None,
            kind: PageKind::Page,
            tags: vec!["guide".into(), "offline".into()],
            favorite: true,
            locked: false,
            encrypted: false,
            archived_at: None,
            trashed_at: None,
            daily_date: None,
            order: 0,
            created_at: now,
            updated_at: now,
            last_opened_at: Some(now),
            extra_frontmatter: BTreeMap::new(),
            file_path: Some("Getting Started.md".into()),
            comments: Vec::new(),
        };
        let doc = BlockDoc {
            blocks: vec![
                Block::new(BlockKind::Heading1, "Welcome to Meteon"),
                Block::new(
                    BlockKind::Paragraph,
                    "All notes, databases, tasks, flashcards, and canvases stay on your device as local files.",
                ),
                Block::new(BlockKind::Todo, "Create your first page or journal entry"),
            ],
        };
        self.pages.push(page);
        self.docs.insert(p_id.clone(), doc.clone());
        self.histories.insert(p_id.clone(), EditorHistory::new(64));
        if self.databases.is_empty() {
            self.databases.push(sample_travel_database(now));
        }
        if self.tasks.is_empty() {
            self.tasks.push(TaskItem {
                id: Uuid::new_v4().to_string(),
                page_id: Some(p_id),
                title: "Explore offline templates".into(),
                notes: String::new(),
                done: false,
                priority: Priority::Medium,
                due_date: Some(today),
                start_date: None,
                repeat: Recurrence::None,
                reminder_at: None,
                tags: vec!["guide".into()],
                subtasks: Vec::new(),
                depends_on: Vec::new(),
            });
        }
        self.is_first_launch_empty = false;
        self.persist_workspace();
        self.toast = Some("Starter workspace added".into());
    }

    pub fn snapshot(&self) -> WorkspaceSnapshot {
        WorkspaceSnapshot {
            version: 1,
            prefs: self.prefs.clone(),
            pages: self.pages.clone(),
            databases: self.databases.clone(),
            tasks: self.tasks.clone(),
            notifications: self.notifications.clone(),
            canvas_doc: self.canvas_doc.clone(),
            mindmaps: self.mindmaps.clone(),
            flashcards: self.flashcards.clone(),
            custom_templates: self.custom_templates.clone(),
            snapshots: self.snapshots.clone(),
            assistant: self.assistant.clone(),
        }
    }

    pub fn persist_workspace(&mut self) {
        let snap = self.snapshot();
        match save_workspace(&self.vault_dir, &snap, &self.docs) {
            Ok(()) => self.status_message = "Saved locally".into(),
            Err(e) => self.status_message = format!("Save error: {e}"),
        }
    }

    pub fn persist_prefs(&mut self) {
        self.persist_workspace();
    }

    pub fn navigate(&mut self, next: Route) {
        if self.route != next {
            let current = std::mem::replace(&mut self.route, next);
            self.nav_stack.push(current);
            if self.nav_stack.len() > 32 {
                self.nav_stack.remove(0);
            }
        }
        self.drawer_open = false;
        self.slash_sheet_open = false;
        self.home_customize_open = false;
        if let Route::Page(id) = &self.route
            && let Some(p) = self.pages.iter_mut().find(|p| &p.id == id)
        {
            p.last_opened_at = Some(now_unix());
        }
    }

    pub fn go_back(&mut self) -> bool {
        if self.show_gallery {
            self.show_gallery = false;
            return true;
        }
        for flag in [
            &mut self.new_menu_open,
            &mut self.workspace_menu_open,
            &mut self.workspaces_sheet_open,
            &mut self.home_sort_menu_open,
            &mut self.help_sheet_open,
            &mut self.search_filters_open,
            &mut self.page_actions_open,
            &mut self.block_menu_open,
            &mut self.page_format_open,
            &mut self.icon_picker_open,
            &mut self.cover_picker_open,
            &mut self.move_sheet_open,
            &mut self.export_sheet_open,
            &mut self.history_sheet_open,
            &mut self.comments_sheet_open,
            &mut self.db_layout_picker_open,
            &mut self.db_view_settings_open,
            &mut self.inbox_filter_open,
            &mut self.chats_sheet_open,
        ] {
            if *flag {
                *flag = false;
                return true;
            }
        }
        if self.assistant_open {
            self.assistant_open = false;
            return true;
        }
        if self.slash_sheet_open {
            self.slash_sheet_open = false;
            return true;
        }
        if self.home_customize_open {
            self.home_customize_open = false;
            return true;
        }
        if self.drawer_open {
            self.drawer_open = false;
            return true;
        }
        if self.preview_template_id.is_some() {
            self.preview_template_id = None;
            return true;
        }
        if self.selected_db_row.is_some() {
            self.selected_db_row = None;
            return true;
        }
        if let Route::Settings(tab) = self.route
            && tab != SettingsTab::Index
        {
            self.route = Route::Settings(SettingsTab::Index);
            return true;
        }
        if let Some(prev) = self.nav_stack.pop() {
            self.route = prev;
            return true;
        }
        if !matches!(self.route, Route::Home) {
            self.route = Route::Home;
            return true;
        }
        false
    }

    pub fn create_page(&mut self, title: &str, icon: Option<&str>, doc: BlockDoc) -> PageId {
        let now = now_unix();
        let id = format!("p-{}", Uuid::new_v4());
        let safe_title = if title.trim().is_empty() {
            "Untitled".to_string()
        } else {
            title.trim().to_string()
        };
        let safe_file = safe_title
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect::<String>();
        let page = PageMeta {
            id: id.clone(),
            parent_id: None,
            title: safe_title,
            icon: icon.map(str::to_string),
            cover: None,
            kind: PageKind::Page,
            tags: Vec::new(),
            favorite: false,
            locked: false,
            encrypted: false,
            archived_at: None,
            trashed_at: None,
            daily_date: None,
            order: self.pages.len() as i64,
            created_at: now,
            updated_at: now,
            last_opened_at: Some(now),
            extra_frontmatter: BTreeMap::new(),
            file_path: Some(format!("{safe_file}-{}.md", &id[..8.min(id.len())])),
            comments: Vec::new(),
        };
        self.pages.push(page);
        self.docs.insert(id.clone(), doc.clone());
        self.histories.insert(id.clone(), EditorHistory::new(64));
        self.is_first_launch_empty = false;
        self.persist_workspace();
        self.navigate(Route::Page(id.clone()));
        self.toast = Some("Page created".into());
        id
    }

    pub fn open_or_create_today_journal(&mut self) -> PageId {
        let today = today_iso();
        self.journal_date = today.clone();
        if let Some(id) = self
            .pages
            .iter()
            .find(|p| p.daily_date.as_deref() == Some(today.as_str()) && p.trashed_at.is_none())
            .map(|p| p.id.clone())
        {
            self.navigate(Route::Page(id.clone()));
            return id;
        }
        let doc = BlockDoc {
            blocks: vec![
                Block::new(BlockKind::Heading2, "Priorities"),
                Block::new(BlockKind::Todo, ""),
                Block::new(BlockKind::Heading2, "Notes & reflection"),
                Block::new(BlockKind::Paragraph, ""),
            ],
        };
        self.create_page(&today, Some("📅"), doc)
    }

    pub fn save_quick_capture(&mut self) {
        let clean = self.quick_capture_text.trim().to_string();
        if clean.is_empty() {
            return;
        }
        if self.quick_capture_to_journal {
            let pid = self.open_or_create_today_journal();
            if let Some(doc) = self.docs.get_mut(&pid) {
                doc.blocks.push(Block::new(BlockKind::Paragraph, &clean));
            }
            self.persist_workspace();
            self.toast = Some("Saved to today's journal".into());
        } else {
            let title = clean.lines().next().unwrap_or("Captured note");
            let doc = BlockDoc {
                blocks: vec![Block::new(BlockKind::Paragraph, &clean)],
            };
            self.create_page(title, None, doc);
            self.toast = Some("Captured to new page".into());
        }
        self.quick_capture_text.clear();
    }

    pub fn save_page_snapshot(&mut self, page_id: &str) {
        let Some(page) = self.pages.iter().find(|p| p.id == page_id) else {
            return;
        };
        let Some(doc) = self.docs.get(page_id) else {
            return;
        };
        let md = serialize_blocks_markdown(doc);
        let snap = PageSnapshot {
            id: Uuid::new_v4().to_string(),
            saved_at: now_unix(),
            title: page.title.clone(),
            markdown: md,
        };
        self.snapshots
            .entry(page_id.to_string())
            .or_default()
            .push(snap);
        self.persist_workspace();
        self.toast = Some("Revision snapshot saved".into());
    }

    pub fn restore_page_snapshot(&mut self, page_id: &str, snap_id: &str) {
        // Save current version first so restoring never destroys the replaced version.
        self.save_page_snapshot(page_id);
        let Some(snaps) = self.snapshots.get(page_id) else {
            return;
        };
        let Some(target) = snaps.iter().find(|s| s.id == snap_id).cloned() else {
            return;
        };
        if let Some(page) = self.pages.iter_mut().find(|p| p.id == page_id) {
            page.title = target.title;
            page.updated_at = now_unix();
        }
        let restored = meteon_core::markdown::parse_markdown_blocks(&target.markdown);
        self.docs.insert(page_id.to_string(), restored);
        self.persist_workspace();
        self.toast = Some("Revision restored (previous version preserved)".into());
    }

    pub fn persist_page(&mut self, page_id: &str) {
        if let Some(p) = self.pages.iter_mut().find(|p| p.id == page_id) {
            p.updated_at = now_unix();
        }
        self.persist_workspace();
    }

    pub fn add_comment(&mut self, page_id: &str, body: &str) {
        let clean = body.trim();
        if clean.is_empty() {
            return;
        }
        let author = if self.prefs.profile.display_name.trim().is_empty() {
            "Local Note".into()
        } else {
            self.prefs.profile.display_name.trim().into()
        };
        if let Some(p) = self.pages.iter_mut().find(|p| p.id == page_id) {
            p.comments.push(LocalComment {
                id: Uuid::new_v4().to_string(),
                author,
                body: clean.into(),
                quote: None,
                created_at: now_unix(),
                resolved: false,
            });
        }
        self.new_page_comment.clear();
        self.persist_workspace();
        self.toast = Some("Comment added locally".into());
    }

    pub fn toggle_comment_resolved(&mut self, page_id: &str, comment_id: &str) {
        if let Some(p) = self.pages.iter_mut().find(|p| p.id == page_id)
            && let Some(c) = p.comments.iter_mut().find(|c| c.id == comment_id)
        {
            c.resolved = !c.resolved;
        }
        self.persist_workspace();
    }

    pub fn toggle_home_section(&mut self, section: HomeSection) {
        if self.prefs.hidden_home_sections.contains(&section) {
            self.prefs.hidden_home_sections.retain(|s| *s != section);
        } else {
            self.prefs.hidden_home_sections.push(section);
        }
        self.persist_workspace();
    }

    pub fn is_home_section_shown(&self, section: HomeSection) -> bool {
        !self.prefs.hidden_home_sections.contains(&section)
    }

    pub fn set_theme(&mut self, mode: ThemeMode) {
        self.prefs.theme = mode;
        self.persist_workspace();
    }

    pub fn set_language(&mut self, lang: AppLanguage) {
        self.prefs.language = lang;
        self.persist_workspace();
    }

    pub fn create_and_switch_vault(&mut self, name: &str) {
        let clean: String = name
            .trim()
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        if clean.is_empty() {
            return;
        }
        let target = self.config_dir.join("vaults").join(&clean);
        if std::fs::create_dir_all(&target).is_ok() {
            self.persist_workspace();
            self.switch_vault(target);
            self.vault_new_name.clear();
        }
    }

    pub fn switch_vault(&mut self, target: PathBuf) {
        if !target.is_dir() {
            return;
        }
        self.registry.active_vault = Some(target.clone());
        if !self.registry.recent_vaults.contains(&target) {
            self.registry.recent_vaults.push(target.clone());
        }
        let _ = save_registry(&self.config_dir, &self.registry);
        let (snap, docs, _) = load_workspace(&target);
        self.vault_dir = target;
        self.prefs = snap.prefs;
        self.pages = snap.pages;
        self.docs = docs;
        self.databases = snap.databases;
        self.tasks = snap.tasks;
        self.notifications = snap.notifications;
        self.canvas_doc = snap.canvas_doc;
        self.mindmaps = snap.mindmaps;
        self.flashcards = snap.flashcards;
        self.custom_templates = snap.custom_templates;
        self.snapshots = snap.snapshots;
        self.assistant = snap.assistant;
        self.histories.clear();
        for p in &self.pages {
            self.histories.insert(p.id.clone(), EditorHistory::new(64));
        }
        self.toast = Some("Switched local vault".into());
    }

    pub fn migrate_discovered_vault(&mut self, source: PathBuf) {
        let dest = self.config_dir.join("vaults").join("migrated");
        let bak = self.config_dir.join("backups").join("pre-migration");
        let rep = migrate_vault_safe(&source, &dest, &bak);
        if rep.checksum_verified {
            self.switch_vault(dest);
            self.toast = Some(format!("Migrated {} files safely", rep.copied_files));
        } else {
            self.toast = Some(format!(
                "Migration partial: {} failed",
                rep.failed_files.len()
            ));
        }
    }

    pub fn export_backup_to_disk(&mut self) {
        match build_backup(&self.vault_dir, &self.prefs, now_unix()) {
            Ok(bak) => {
                if let Ok(bytes) = serde_json::to_vec_pretty(&bak) {
                    let target = self.vault_dir.join(".meteon").join("backup-latest.json");
                    match atomic_write_bytes(&target, &bytes) {
                        Ok(()) => self.toast = Some("Local backup saved.".into()),
                        Err(e) => self.toast = Some(format!("Backup failed: {e}")),
                    }
                }
            }
            Err(e) => self.toast = Some(format!("Backup failed: {e}")),
        }
    }

    pub fn add_database_row(&mut self, db_idx: usize, title: &str, status: &str) {
        let now = now_unix();
        if let Some(db) = self.databases.get_mut(db_idx) {
            let row = DatabaseRow {
                id: Uuid::new_v4().to_string(),
                title: if title.trim().is_empty() {
                    "New item".into()
                } else {
                    title.trim().into()
                },
                values: BTreeMap::from([
                    ("status".into(), PropValue::Text(status.to_string())),
                    ("date".into(), PropValue::Text(today_iso())),
                ]),
                parent_row_id: None,
                created_at: now,
                updated_at: now,
            };
            db.rows.push(row);
            self.db_new_row_title.clear();
            self.persist_workspace();
            self.toast = Some("Added row".into());
        }
    }

    pub fn ensure_default_database(&mut self) -> PageId {
        if let Some(db) = self.databases.first() {
            return db.id.clone();
        }
        let db = sample_travel_database(now_unix());
        let id = db.id.clone();
        self.databases.push(db);
        self.persist_workspace();
        id
    }

    pub fn add_task(&mut self, title: &str) {
        let clean = title.trim();
        if clean.is_empty() {
            return;
        }
        self.tasks.push(TaskItem {
            id: Uuid::new_v4().to_string(),
            page_id: None,
            title: clean.to_string(),
            notes: String::new(),
            done: false,
            priority: Priority::Medium,
            due_date: Some(self.calendar_selected_date.clone()),
            start_date: None,
            repeat: Recurrence::None,
            reminder_at: None,
            tags: Vec::new(),
            subtasks: Vec::new(),
            depends_on: Vec::new(),
        });
        self.new_task_text.clear();
        let native_ok = crate::platform::android::schedule_local_reminder(clean, now_unix());
        self.persist_workspace();
        self.toast = Some(if native_ok {
            "Task added & reminder scheduled".into()
        } else {
            "Task saved locally".into()
        });
    }

    pub fn toggle_task_done(&mut self, task_id: &str) {
        let mut next_occ = None;
        if let Some(t) = self.tasks.iter_mut().find(|t| t.id == task_id) {
            t.toggle_done();
            if t.done {
                next_occ = t.next_occurrence(Uuid::new_v4().to_string());
            }
        }
        if let Some(next) = next_occ {
            self.tasks.push(next);
        }
        self.persist_workspace();
    }

    pub fn add_flashcard(&mut self, deck: &str, question: &str, answer: &str) {
        let q = question.trim();
        let a = answer.trim();
        if q.is_empty() || a.is_empty() {
            return;
        }
        self.flashcards.push(Flashcard {
            id: Uuid::new_v4().to_string(),
            deck: if deck.trim().is_empty() {
                "General".into()
            } else {
                deck.trim().into()
            },
            question: q.into(),
            answer: a.into(),
            interval_days: 0,
            ease: 2.5,
            reps: 0,
            due_at: 0,
        });
        self.flashcard_new_q.clear();
        self.flashcard_new_a.clear();
        self.persist_workspace();
        self.toast = Some("Flashcard added".into());
    }

    pub fn review_active_card(&mut self, rating: ReviewRating) {
        let now = now_unix();
        let due_idx = self
            .flashcards
            .iter()
            .position(|c| {
                self.flashcard_deck_filter
                    .as_deref()
                    .is_none_or(|d| c.deck == d)
                    && c.due_at <= now
            })
            .or_else(|| {
                self.flashcards.iter().position(|c| {
                    self.flashcard_deck_filter
                        .as_deref()
                        .is_none_or(|d| c.deck == d)
                })
            });
        if let Some(idx) = due_idx {
            self.flashcards[idx].review(rating, now);
            self.review_revealed = false;
            self.persist_workspace();
            self.toast = Some("Scheduled next review".into());
        }
    }

    pub fn save_ai_provider_config(&mut self) {
        let p = self.selected_ai_provider;
        let cfg = ProviderConfig {
            api_key: self.ai_key_draft.trim().to_string(),
            model: self.ai_model_draft.trim().to_string(),
            base_url: p.default_base_url().to_string(),
        };
        self.assistant.set_config(p, cfg);
        self.assistant.model = self.ai_model_draft.trim().to_string();
        self.persist_workspace();
        self.toast = Some(format!("Saved {} config locally", p.label()));
    }

    pub fn preview_assistant_share(&mut self) {
        if !self.prefs.assistant_enabled {
            self.toast = Some("Enable the optional AI assistant in Settings first.".into());
            return;
        }
        let refs: Vec<&PageMeta> = self.pages.iter().collect();
        let preview = build_consent_preview(
            self.selected_ai_provider.label(),
            &self.ai_model_draft,
            &refs,
            self.assistant_draft.trim(),
        );
        self.assistant.pending_consent = Some(preview);
    }

    pub fn confirm_assistant_local_log(&mut self) {
        let prompt = self.assistant_draft.trim().to_string();
        if prompt.is_empty() {
            return;
        }
        let now = now_unix();
        let provider = self.selected_ai_provider;
        let cfg = self.assistant.config_for(provider);
        let context_titles: Vec<String> = self
            .pages
            .iter()
            .filter(|p| can_share_page_with_ai(p))
            .take(12)
            .map(|p| p.display_title().to_string())
            .collect();
        let system_prompt = format!(
            "You are a concise writing assistant inside Meteon, a local-first workspace. Unlocked page titles available: {}",
            context_titles.join(", ")
        );
        self.assistant.messages.push(AssistantMessage {
            id: Uuid::new_v4().to_string(),
            role: "user".into(),
            content: prompt.clone(),
            created_at: now,
            provider: provider.label().into(),
        });
        self.assistant_last_prompt = prompt.clone();
        self.assistant.pending_consent = None;
        self.assistant_draft.clear();
        let worker = crate::ai_worker::AiWorker::spawn(provider, cfg, system_prompt, prompt);
        self.ai_worker = Some(Arc::new(Mutex::new(worker)));
        self.assistant_in_flight = true;
        self.persist_workspace();
    }

    pub fn poll_ai_worker(&mut self) {
        let result = if let Some(w_arc) = &self.ai_worker {
            if let Ok(guard) = w_arc.lock() {
                guard.try_poll()
            } else {
                None
            }
        } else {
            return;
        };
        if let Some(res) = result {
            let content = match res.outcome {
                Ok(ans) => ans,
                Err(err) => format!("Error: {err}"),
            };
            self.assistant.messages.push(AssistantMessage {
                id: Uuid::new_v4().to_string(),
                role: "assistant".into(),
                content,
                created_at: now_unix(),
                provider: res.provider_label,
            });
            self.assistant_in_flight = false;
            self.ai_worker = None;
            self.persist_workspace();
        }
    }

    pub fn cancel_ai_worker(&mut self) {
        if let Some(w_arc) = &self.ai_worker
            && let Ok(guard) = w_arc.lock()
        {
            guard.cancel();
        }
        self.ai_worker = None;
        self.assistant_in_flight = false;
        self.toast = Some("Cancelled assistant request".into());
    }

    pub fn clear_ai_history(&mut self) {
        self.assistant.messages.clear();
        self.persist_workspace();
        self.toast = Some("Cleared local chat history".into());
    }

    pub fn shift_calendar_month(&mut self, delta: i32) {
        let mut y = self.calendar_year;
        let mut m = self.calendar_month as i32 + delta;
        while m < 1 {
            m += 12;
            y -= 1;
        }
        while m > 12 {
            m -= 12;
            y += 1;
        }
        self.calendar_year = y;
        self.calendar_month = m as u32;
    }

    pub fn filtered_templates(&self) -> Vec<BuiltinTemplate> {
        let q = self.template_query.trim().to_lowercase();
        builtin_templates()
            .into_iter()
            .filter(|t| {
                self.template_category.is_none_or(|c| c == t.category)
                    && (q.is_empty()
                        || t.title.to_lowercase().contains(&q)
                        || t.description.to_lowercase().contains(&q))
            })
            .collect()
    }

    pub fn push_editor_history(&mut self, page_id: &str) {
        if let Some(doc) = self.docs.get(page_id).cloned() {
            self.histories
                .entry(page_id.to_string())
                .or_insert_with(|| EditorHistory::new(64))
                .push(doc);
        }
    }

    pub fn undo_page(&mut self, page_id: &str) {
        let Some(cur) = self.docs.get(page_id).cloned() else {
            return;
        };
        if let Some(hist) = self.histories.get_mut(page_id)
            && let Some(prev) = hist.undo(cur)
        {
            self.docs.insert(page_id.to_string(), prev);
            self.persist_page(page_id);
        }
    }

    pub fn redo_page(&mut self, page_id: &str) {
        let Some(cur) = self.docs.get(page_id).cloned() else {
            return;
        };
        if let Some(hist) = self.histories.get_mut(page_id)
            && let Some(next) = hist.redo(cur)
        {
            self.docs.insert(page_id.to_string(), next);
            self.persist_page(page_id);
        }
    }

    pub fn create_from_template(&mut self, tpl: &BuiltinTemplate) {
        let doc = tpl.build_doc();
        self.create_page(tpl.title, Some(tpl.icon), doc);
    }

    pub fn toggle_tree_node(&mut self, id: &str) {
        if let Some(pos) = self.expanded_tree_ids.iter().position(|x| x == id) {
            self.expanded_tree_ids.remove(pos);
        } else {
            self.expanded_tree_ids.push(id.to_string());
        }
    }

    pub fn start_new_chat(&mut self) {
        let title = format!("Chat {}", self.local_chats.len() + 1);
        self.local_chats.push(title);
        self.chats_sheet_open = false;
        self.assistant_open = true;
    }

    pub fn duplicate_page(&mut self, page_id: &str) {
        let Some(orig) = self.pages.iter().find(|p| p.id == page_id).cloned() else {
            return;
        };
        let doc = self
            .docs
            .get(page_id)
            .cloned()
            .unwrap_or_else(BlockDoc::with_empty_paragraph);
        let title = format!("{} (copy)", orig.display_title());
        self.create_page(&title, orig.icon.as_deref(), doc);
    }

    pub fn insert_block(&mut self, page_id: &str, block: Block) {
        self.push_editor_history(page_id);
        let doc = self.docs.entry(page_id.to_string()).or_default();
        let idx = self
            .focused_block_index
            .map(|i| (i + 1).min(doc.blocks.len()))
            .unwrap_or(doc.blocks.len());
        doc.blocks.insert(idx, block);
        self.focused_block_index = Some(idx);
        self.persist_page(page_id);
    }

    pub fn update_block_text(&mut self, page_id: &str, idx: usize, val: String) {
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(blk) = doc.blocks.get_mut(idx)
        {
            blk.text = val;
            self.persist_page(page_id);
        }
    }

    pub fn toggle_todo_block(&mut self, page_id: &str, idx: usize) {
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(blk) = doc.blocks.get_mut(idx)
        {
            blk.checked = !blk.checked;
            self.persist_page(page_id);
        }
    }

    pub fn move_block(&mut self, page_id: &str, idx: usize, delta: isize) {
        let Some(doc) = self.docs.get_mut(page_id) else {
            return;
        };
        let target = idx as isize + delta;
        if target < 0 || target as usize >= doc.blocks.len() {
            return;
        }
        doc.blocks.swap(idx, target as usize);
        self.focused_block_index = Some(target as usize);
        self.persist_page(page_id);
    }

    pub fn add_db_row(&mut self, db_id: &str, title: &str) {
        let idx = self
            .databases
            .iter()
            .position(|d| d.id == db_id)
            .unwrap_or(0);
        if idx < self.databases.len() {
            self.add_database_row(idx, title, "Planned");
        }
    }

    pub fn set_db_layout(&mut self, db_id: &str, layout: meteon_core::database::DatabaseViewKind) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            db.active_view = layout;
            self.persist_workspace();
        }
    }

    pub fn export_backup_now(&mut self) {
        self.export_backup_to_disk();
    }

    pub fn send_assistant_confirmed(&mut self) {
        self.confirm_assistant_local_log();
    }

    /// Rich sample vault for debug emulator builds only (never runs in release builds).
    #[cfg(debug_assertions)]
    pub fn seed_debug_vault(&mut self) {
        let now = now_unix();
        let today = today_iso();
        if self.prefs.profile.display_name.is_empty() {
            self.prefs.profile.display_name = "Alex".into();
        }
        let mk = |id: &str,
                  parent: Option<&str>,
                  title: &str,
                  icon: &str,
                  cover: Option<&str>,
                  fav: bool,
                  order: i64| PageMeta {
            id: id.into(),
            parent_id: parent.map(str::to_string),
            title: title.into(),
            icon: Some(icon.into()),
            cover: cover.map(str::to_string),
            kind: PageKind::Page,
            tags: vec!["notes".into()],
            favorite: fav,
            locked: false,
            encrypted: false,
            archived_at: None,
            trashed_at: None,
            daily_date: None,
            order,
            created_at: now - order * 3600,
            updated_at: now - order * 600,
            last_opened_at: Some(now - order * 600),
            extra_frontmatter: BTreeMap::new(),
            file_path: Some(format!("{id}.md")),
            comments: Vec::new(),
        };
        let p1 = mk(
            "dbg-welcome",
            None,
            "Welcome to Meteon",
            "✦",
            Some("ocean"),
            true,
            0,
        );
        let p2 = mk("dbg-todo", None, "To do list", "✅", Some("sand"), true, 1);
        let p3 = mk(
            "dbg-notes",
            None,
            "Design notes",
            "🎨",
            Some("forest"),
            false,
            2,
        );
        let p4 = mk(
            "dbg-child",
            Some("dbg-notes"),
            "Color tokens",
            "🎯",
            None,
            false,
            3,
        );
        self.pages.extend([p1, p2, p3, p4]);
        self.expanded_tree_ids.push("dbg-notes".into());
        self.docs.insert(
            "dbg-welcome".into(),
            BlockDoc {
                blocks: vec![
                    Block::new(
                        BlockKind::Callout,
                        "Private, offline-first workspace stored as plain Markdown files.",
                    ),
                    Block::new(BlockKind::Heading2, "Quick start"),
                    Block::new(
                        BlockKind::Todo,
                        "Open the Home screen to see Recents & Private pages",
                    ),
                    Block::new(
                        BlockKind::Todo,
                        "Tap + in the floating dock to create a page",
                    ),
                    Block::new(BlockKind::Quote, "Calm tools let you focus on your ideas."),
                ],
            },
        );
        self.docs.insert(
            "dbg-todo".into(),
            BlockDoc {
                blocks: vec![
                    Block::new(BlockKind::BulletList, "Finish weekly plan"),
                    Block::new(BlockKind::BulletList, "Pick up groceries"),
                    Block::new(BlockKind::BulletList, "Review reading notes"),
                ],
            },
        );
        self.docs.insert(
            "dbg-notes".into(),
            BlockDoc {
                blocks: vec![Block::new(
                    BlockKind::Paragraph,
                    "Typography uses Inter, Source Serif 4, and JetBrains Mono.",
                )],
            },
        );
        self.docs.insert(
            "dbg-child".into(),
            BlockDoc {
                blocks: vec![Block::new(
                    BlockKind::Code,
                    "#FAF8F6  #FFFFFF  #2C2C2B  #2783DE",
                )],
            },
        );
        for p in &self.pages {
            self.histories.insert(p.id.clone(), EditorHistory::new(64));
        }
        if self.databases.is_empty() {
            self.databases.push(sample_travel_database(now));
        }
        if self.tasks.is_empty() {
            self.tasks.push(TaskItem {
                id: "dbg-t1".into(),
                page_id: None,
                title: "Review offline templates".into(),
                notes: String::new(),
                done: false,
                priority: Priority::High,
                due_date: Some(today.clone()),
                start_date: None,
                repeat: Recurrence::None,
                reminder_at: None,
                tags: vec!["plan".into()],
                subtasks: Vec::new(),
                depends_on: Vec::new(),
            });
            self.tasks.push(TaskItem {
                id: "dbg-t2".into(),
                page_id: None,
                title: "Export local backup".into(),
                notes: String::new(),
                done: true,
                priority: Priority::Medium,
                due_date: Some(today),
                start_date: None,
                repeat: Recurrence::None,
                reminder_at: None,
                tags: Vec::new(),
                subtasks: Vec::new(),
                depends_on: Vec::new(),
            });
        }
        if self.notifications.is_empty() {
            self.notifications.push(NotificationItem {
                id: "dbg-n1".into(),
                title: "Reminder: Review offline templates".into(),
                body: "Due today · Tasks".into(),
                due_at: now,
                read: false,
                archived: false,
                page_id: Some("dbg-todo".into()),
            });
        }
    }
}

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use meteon_core::{
    AppLanguage, AppPreferences, HomeSection, LocalComment, NotificationItem, PageId, PageKind,
    PageMeta, PageSnapshot, Route, SettingsTab, ThemeMode,
    assistant::{
        AiProvider, AssistantMessage, AssistantState, ProviderConfig, build_consent_preview,
        can_share_page_with_ai, load_provider_secrets, save_provider_secrets,
    },
    canvas::CanvasDoc,
    clock::{now_unix, parse_iso_date, today_iso, unix_to_ymd},
    commands::{self, HistoryEntry, PageHistory},
    database::{
        AutomationRule, ColorRule, DatabaseDef, FilterOp, FilterRule, PropValue, PropertyType,
        RollupOp, RowOpenMode, SortRule, add_property, add_select_option, delete_property,
        delete_row, duplicate_row, move_property, run_button_property, sample_travel_database,
        set_row_value, toggle_relation_link, update_row_title,
    },
    editor::{Block, BlockDoc, BlockKind},
    flashcards::{Flashcard, ReviewRating},
    markdown::serialize_blocks_markdown,
    migration::{DiscoveredVault, discover_legacy_vaults, migrate_vault_safe},
    mindmap::MindMapDoc,
    portability::export_page_html,
    repository::{
        VaultRegistry, WorkspaceSnapshot, load_registry, load_workspace_checked, save_registry,
        save_workspace,
    },
    storage::{atomic_write_bytes, build_backup, safe_filename},
    tasks::{
        CalendarViewMode, Priority, Recurrence, TaskFilter, TaskItem, add_subtask, delete_subtask,
        delete_task, sync_overdue_notifications, toggle_subtask,
    },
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
    pub histories: BTreeMap<PageId, PageHistory>,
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
    pub db_props_sheet_open: bool,
    pub db_filter_sheet_open: bool,
    pub db_sort_sheet_open: bool,
    pub db_color_rules_open: bool,
    pub db_automations_open: bool,
    pub db_import_csv_open: bool,
    pub db_create_sheet_open: bool,
    pub db_new_db_name: String,
    pub db_new_prop_name: String,
    pub db_new_prop_type: PropertyType,
    pub db_new_prop_option: String,
    pub db_new_filter_prop: String,
    pub db_new_filter_op: FilterOp,
    pub db_new_filter_val: String,
    pub db_color_prop: String,
    pub db_color_eq: String,
    pub db_color_name: String,
    pub db_auto_trigger: String,
    pub db_auto_prop: String,
    pub db_auto_val: String,
    pub db_csv_draft: String,
    pub db_cal_year: i32,
    pub db_cal_month: u32,
    pub db_cal_selected_day: Option<String>,
    pub db_form_values: BTreeMap<String, PropValue>,
    pub db_form_rev: u64,
    pub db_row_confirm_delete: Option<String>,
    pub db_rev: u64,
    pub db_cache_key: (String, u64, String),
    pub db_cached_indices: Vec<usize>,
    pub inbox_filter: usize,
    pub inbox_filter_open: bool,
    pub inbox_new_reminder_open: bool,
    pub reminder_draft_title: String,
    pub reminder_draft_body: String,
    pub reminder_delay_idx: usize,
    pub task_filter: TaskFilter,
    pub selected_task_id: Option<String>,
    pub task_confirm_delete: Option<String>,
    pub task_subtask_draft: String,
    pub selected_canvas_node_id: Option<String>,
    pub canvas_connect_from: Option<String>,
    pub selected_mindmap_node_id: Option<String>,
    pub graph_local_mode: bool,
    pub graph_center_page_id: Option<String>,
    pub flashcard_review_open: bool,
    pub flashcard_new_deck: String,
    pub tag_query: String,
    pub selected_tag: Option<String>,
    pub tag_rename_draft: String,
    pub active_pdf_path: Option<String>,
    pub pdf_new_name: String,
    pub pdf_search_query: String,
    pub pdf_hl_quote: String,
    pub pdf_hl_note: String,
    pub pdf_sticky_draft: String,
    pub pdf_page_text_draft: String,
    pub chats_sheet_open: bool,
    pub local_chats: Vec<String>,
    pub assistant_persona_name: String,
    pub expanded_tree_ids: Vec<String>,
    pub save_worker: Arc<crate::save_worker::SaveWorker>,
    pub block_revisions: BTreeMap<String, u64>,
    pub title_revisions: BTreeMap<PageId, u64>,
    pub focused_block_id: Option<String>,
    pub pending_focus_block_id: Option<String>,
    pub pending_focus_title: bool,
    pub last_save_error: Option<String>,
    pub corrupt_warning: Option<String>,
    pub read_only_corrupt: bool,
    pub move_search_query: String,
    pub confirm_delete_forever: Option<PageId>,
    pub confirm_empty_trash: bool,
    pub block_actions_open: bool,
    pub active_tab_by_block: BTreeMap<String, usize>,
    pub editor_trigger: Option<commands::EditorTrigger>,
    pub attachments: Vec<meteon_core::assets::AttachmentMeta>,
    pub preview_snapshot_id: Option<String>,
    pub comment_filter: usize,
    pub comment_reply_to: Option<String>,
    pub comment_reply_draft: String,
    pub new_ws_name: String,
    pub ws_rename_draft: String,
    pub ws_delete_confirm: String,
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
        let mut last_save_error = None;
        if registry.active_vault.is_none() {
            registry.active_vault = Some(vault_dir.clone());
            if !registry.recent_vaults.contains(&vault_dir) {
                registry.recent_vaults.push(vault_dir.clone());
            }
            if let Err(e) = save_registry(&config_dir, &registry) {
                last_save_error = Some(format!("Could not save vault registry: {e}"));
            }
        }

        let outcome = load_workspace_checked(&vault_dir);
        let mut snap = outcome.snapshot;
        let docs = outcome.docs;
        let existed = outcome.existed;
        let corrupt_warning = outcome.warning;
        let read_only_corrupt = outcome.read_only_corrupt;

        // Rehydrate API keys from app-private storage outside the vault
        let secrets = load_provider_secrets(&config_dir);
        for (pid, key) in secrets {
            if let Some(cfg) = snap.assistant.provider_configs.get_mut(&pid) {
                cfg.api_key = key;
            }
        }

        let discovered_vaults =
            discover_legacy_vaults(&crate::platform::android::legacy_vault_candidates());
        let today = today_iso();
        let (cy, cm, _) = parse_iso_date(&today).unwrap_or_else(|| {
            let (y, m, d) = unix_to_ymd(now_unix());
            (y, m, d)
        });

        let mut histories = BTreeMap::new();
        for p in &snap.pages {
            histories.insert(p.id.clone(), PageHistory::new(64));
        }

        let is_first_launch_empty =
            !existed && snap.pages.is_empty() && snap.databases.is_empty() && snap.tasks.is_empty();
        let start_onboarding =
            is_first_launch_empty && !snap.onboarding_complete && !read_only_corrupt;
        let expanded_tree_ids = snap.expanded_tree_ids.clone();
        let local_chats = snap.local_chats.clone();
        let assistant_persona_name = if snap.assistant_persona_name.trim().is_empty() {
            "Assistant".into()
        } else {
            snap.assistant_persona_name.clone()
        };
        let onboarding_complete = snap.onboarding_complete || !start_onboarding;
        let onboarding_step = if start_onboarding { 1 } else { 0 };
        let save_worker = Arc::new(crate::save_worker::SaveWorker::spawn());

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
            db_form_status: String::new(),
            selected_db_row: None,
            journal_date: today.clone(),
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
            onboarding_complete,
            onboarding_step,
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
            db_props_sheet_open: false,
            db_filter_sheet_open: false,
            db_sort_sheet_open: false,
            db_color_rules_open: false,
            db_automations_open: false,
            db_import_csv_open: false,
            db_create_sheet_open: false,
            db_new_db_name: String::new(),
            db_new_prop_name: String::new(),
            db_new_prop_type: PropertyType::Text,
            db_new_prop_option: String::new(),
            db_new_filter_prop: String::new(),
            db_new_filter_op: FilterOp::Contains,
            db_new_filter_val: String::new(),
            db_color_prop: String::new(),
            db_color_eq: String::new(),
            db_color_name: "green".into(),
            db_auto_trigger: String::new(),
            db_auto_prop: String::new(),
            db_auto_val: String::new(),
            db_csv_draft: String::new(),
            db_cal_year: parse_iso_date(&today).map(|d| d.0).unwrap_or(2026),
            db_cal_month: parse_iso_date(&today).map(|d| d.1).unwrap_or(12),
            db_cal_selected_day: Some(today.clone()),
            db_form_values: BTreeMap::new(),
            db_form_rev: 0,
            db_row_confirm_delete: None,
            db_rev: 0,
            db_cache_key: (String::new(), 0, String::new()),
            db_cached_indices: Vec::new(),
            inbox_filter: 0,
            inbox_filter_open: false,
            inbox_new_reminder_open: false,
            reminder_draft_title: String::new(),
            reminder_draft_body: String::new(),
            reminder_delay_idx: 0,
            task_filter: TaskFilter::Open,
            selected_task_id: None,
            task_confirm_delete: None,
            task_subtask_draft: String::new(),
            selected_canvas_node_id: None,
            canvas_connect_from: None,
            selected_mindmap_node_id: None,
            graph_local_mode: false,
            graph_center_page_id: None,
            flashcard_review_open: false,
            flashcard_new_deck: String::new(),
            tag_query: String::new(),
            selected_tag: None,
            tag_rename_draft: String::new(),
            active_pdf_path: None,
            pdf_new_name: String::new(),
            pdf_search_query: String::new(),
            pdf_hl_quote: String::new(),
            pdf_hl_note: String::new(),
            pdf_sticky_draft: String::new(),
            pdf_page_text_draft: String::new(),
            chats_sheet_open: false,
            local_chats,
            assistant_persona_name,
            expanded_tree_ids,
            save_worker,
            block_revisions: BTreeMap::new(),
            title_revisions: BTreeMap::new(),
            focused_block_id: None,
            pending_focus_block_id: None,
            pending_focus_title: false,
            last_save_error,
            corrupt_warning,
            read_only_corrupt,
            move_search_query: String::new(),
            confirm_delete_forever: None,
            confirm_empty_trash: false,
            block_actions_open: false,
            active_tab_by_block: BTreeMap::new(),
            editor_trigger: None,
            attachments: snap.attachments,
            preview_snapshot_id: None,
            comment_filter: 0,
            comment_reply_to: None,
            comment_reply_draft: String::new(),
            new_ws_name: String::new(),
            ws_rename_draft: String::new(),
            ws_delete_confirm: String::new(),
        };
        if state.mindmaps.is_empty() {
            state
                .mindmaps
                .push(MindMapDoc::new("mm-default".into(), "Ideas".into()));
        }
        #[cfg(debug_assertions)]
        if state.pages.is_empty() && state.vault_dir.join(".meteon").join("seed-debug").is_file() {
            state.seed_debug_vault();
            state.onboarding_complete = true;
            state.onboarding_step = 0;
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
            small_text: false,
            full_width: false,
            font: None,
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
        self.histories.insert(p_id.clone(), PageHistory::new(64));
        // No fake sample travel database injected into real vaults (Bug 11).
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
        self.build_snapshot()
    }

    pub fn persist_workspace(&mut self) {
        if self.read_only_corrupt {
            return;
        }
        self.save_worker.schedule(crate::save_worker::PendingBatch {
            vault_dir: self.vault_dir.clone(),
            snapshot: self.build_snapshot(),
            docs: self.docs.clone(),
            dirty_pages: self.pages.iter().map(|p| p.id.clone()).collect(),
            deleted_files: BTreeSet::new(),
            write_meta: true,
        });
    }

    pub fn persist_meta(&mut self) {
        if self.read_only_corrupt {
            return;
        }
        self.save_worker.schedule(crate::save_worker::PendingBatch {
            vault_dir: self.vault_dir.clone(),
            snapshot: self.build_snapshot(),
            docs: BTreeMap::new(),
            dirty_pages: BTreeSet::new(),
            deleted_files: BTreeSet::new(),
            write_meta: true,
        });
    }

    pub fn persist_prefs(&mut self) {
        self.persist_meta();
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
        if let Route::PdfNotes(ref rel) = self.route
            && !rel.is_empty()
        {
            self.active_pdf_path = Some(rel.clone());
        }
        if let Route::TagView(ref tag) = self.route
            && !tag.is_empty()
        {
            self.selected_tag = Some(tag.clone());
            self.tag_rename_draft = tag.clone();
        }
        if matches!(self.route, Route::Inbox) {
            self.sync_inbox_from_tasks();
        }
        if let Route::Database(id) = &self.route {
            let id_c = id.clone();
            self.refresh_db_cache(&id_c);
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
            &mut self.block_actions_open,
            &mut self.page_format_open,
            &mut self.icon_picker_open,
            &mut self.cover_picker_open,
            &mut self.move_sheet_open,
            &mut self.export_sheet_open,
            &mut self.history_sheet_open,
            &mut self.comments_sheet_open,
            &mut self.db_layout_picker_open,
            &mut self.db_view_settings_open,
            &mut self.db_props_sheet_open,
            &mut self.db_filter_sheet_open,
            &mut self.db_sort_sheet_open,
            &mut self.db_color_rules_open,
            &mut self.db_automations_open,
            &mut self.db_import_csv_open,
            &mut self.db_create_sheet_open,
            &mut self.inbox_filter_open,
            &mut self.inbox_new_reminder_open,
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
            self.selected_task_id = None;
            self.selected_canvas_node_id = None;
            self.selected_mindmap_node_id = None;
            self.canvas_connect_from = None;
            self.active_pdf_path = None;
            self.selected_tag = None;
            self.task_confirm_delete = None;
            return true;
        }
        if self.selected_task_id.is_some() {
            self.selected_task_id = None;
            self.task_confirm_delete = None;
            return true;
        }
        if self.selected_canvas_node_id.is_some() {
            self.selected_canvas_node_id = None;
            return true;
        }
        if self.selected_mindmap_node_id.is_some() {
            self.selected_mindmap_node_id = None;
            return true;
        }
        if let Route::Settings(tab) = self.route
            && tab != SettingsTab::Index
        {
            self.route = Route::Settings(SettingsTab::Index);
            return true;
        }
        if let Some(prev) = self.nav_stack.pop() {
            self.flush_saves();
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
        let safe_title = title.trim().to_string();
        let file_stem = if safe_title.is_empty() {
            "Untitled"
        } else {
            safe_title.as_str()
        };
        let safe_file = commands::unique_page_filename(&self.pages, &id, file_stem);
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
            file_path: Some(safe_file),
            comments: Vec::new(),
            small_text: false,
            full_width: false,
            font: None,
        };
        self.pages.push(page);
        self.docs.insert(id.clone(), doc.clone());
        self.histories.insert(id.clone(), PageHistory::new(64));
        self.is_first_launch_empty = false;
        self.persist_workspace();
        self.pending_focus_title = true;
        self.focused_block_id = doc.blocks.first().map(|b| b.id.clone());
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
        let id = self.create_page(&today, Some("📅"), doc);
        if let Some(p) = self.pages.iter_mut().find(|p| p.id == id) {
            p.daily_date = Some(today);
            p.kind = PageKind::Journal;
        }
        self.persist_page(&id);
        id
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
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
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
        self.bump_all_block_revs(page_id);
        self.persist_page(page_id);
        self.toast = Some("Revision restored (previous version preserved)".into());
    }

    pub fn build_snapshot(&self) -> WorkspaceSnapshot {
        WorkspaceSnapshot {
            version: 2,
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
            expanded_tree_ids: self.expanded_tree_ids.clone(),
            onboarding_complete: self.onboarding_complete,
            local_chats: self.local_chats.clone(),
            assistant_persona_name: self.assistant_persona_name.clone(),
            attachments: self.attachments.clone(),
        }
    }

    pub fn persist_page(&mut self, page_id: &str) {
        if self.read_only_corrupt {
            return;
        }
        let now = now_unix();
        if let Some(p) = self.pages.iter_mut().find(|p| p.id == page_id) {
            p.updated_at = now;
        }
        if let Some(p) = self.pages.iter().find(|p| p.id == page_id)
            && let Some(doc) = self.docs.get(page_id)
        {
            commands::maybe_auto_snapshot(&mut self.snapshots, p, doc, now, 300);
        }
        let mut docs = BTreeMap::new();
        if let Some(doc) = self.docs.get(page_id) {
            docs.insert(page_id.to_string(), doc.clone());
        }
        let mut dirty_pages = BTreeSet::new();
        dirty_pages.insert(page_id.to_string());
        self.save_worker.schedule(crate::save_worker::PendingBatch {
            vault_dir: self.vault_dir.clone(),
            snapshot: self.build_snapshot(),
            docs,
            dirty_pages,
            deleted_files: BTreeSet::new(),
            write_meta: true,
        });
    }

    pub fn poll_save_errors(&mut self) {
        if let Some(err) = self.save_worker.take_last_error() {
            self.last_save_error = Some(err);
        }
    }

    pub fn flush_saves(&mut self) {
        if self.read_only_corrupt {
            return;
        }
        if let Err(e) = self.save_worker.flush() {
            self.last_save_error = Some(e);
        }
    }

    pub fn retry_save(&mut self) {
        if self.read_only_corrupt {
            // Re-check disk in case the user restored workspace.json
            let outcome = load_workspace_checked(&self.vault_dir);
            if !outcome.read_only_corrupt {
                self.read_only_corrupt = false;
                self.corrupt_warning = outcome.warning;
                self.toast = Some("Vault recovered".into());
            } else {
                self.corrupt_warning = outcome.warning;
            }
            return;
        }
        self.last_save_error = None;
        let res = save_workspace(&self.vault_dir, &self.build_snapshot(), &self.docs);
        match res {
            Ok(()) => self.toast = Some("Saved".into()),
            Err(e) => self.last_save_error = Some(format!("Save failed: {e}")),
        }
    }

    pub fn export_page_html_to_disk(&mut self, page_id: &str) {
        let Some(page) = self.pages.iter().find(|p| p.id == page_id) else {
            return;
        };
        let Some(doc) = self.docs.get(page_id) else {
            return;
        };
        let md = serialize_blocks_markdown(doc);
        let html = export_page_html(page.display_title(), &md);
        let name = format!("{}.html", safe_filename(page.display_title()));
        let target = self.vault_dir.join(".meteon").join("exports").join(&name);
        match atomic_write_bytes(&target, html.as_bytes()) {
            Ok(()) => self.toast = Some(format!("Exported {name}")),
            Err(e) => self.last_save_error = Some(format!("HTML export failed: {e}")),
        }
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
                block_id: None,
                replies: Vec::new(),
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
        self.flush_saves();
        self.registry.active_vault = Some(target.clone());
        if !self.registry.recent_vaults.contains(&target) {
            self.registry.recent_vaults.push(target.clone());
        }
        if let Err(e) = save_registry(&self.config_dir, &self.registry) {
            self.last_save_error = Some(format!("Could not save vault registry: {e}"));
        }
        let outcome = load_workspace_checked(&target);
        let mut snap = outcome.snapshot;
        let secrets = load_provider_secrets(&self.config_dir);
        for (pid, key) in secrets {
            if let Some(cfg) = snap.assistant.provider_configs.get_mut(&pid) {
                cfg.api_key = key;
            }
        }
        self.vault_dir = target;
        self.prefs = snap.prefs;
        self.pages = snap.pages;
        self.docs = outcome.docs;
        self.databases = snap.databases;
        self.tasks = snap.tasks;
        self.notifications = snap.notifications;
        self.canvas_doc = snap.canvas_doc;
        self.mindmaps = snap.mindmaps;
        self.flashcards = snap.flashcards;
        self.custom_templates = snap.custom_templates;
        self.snapshots = snap.snapshots;
        self.assistant = snap.assistant;
        self.expanded_tree_ids = snap.expanded_tree_ids;
        self.local_chats = snap.local_chats;
        if !snap.assistant_persona_name.trim().is_empty() {
            self.assistant_persona_name = snap.assistant_persona_name;
        }
        self.onboarding_complete = snap.onboarding_complete || !self.pages.is_empty();
        self.onboarding_step =
            if !outcome.existed && !self.onboarding_complete && !outcome.read_only_corrupt {
                1
            } else {
                0
            };
        self.corrupt_warning = outcome.warning;
        self.read_only_corrupt = outcome.read_only_corrupt;
        // Reset navigation & selection state completely (Bug 18)
        self.route = Route::Home;
        self.nav_stack.clear();
        self.selected_db_row = None;
        self.focused_block_index = None;
        self.focused_block_id = None;
        self.pending_focus_block_id = None;
        self.pending_focus_title = false;
        self.block_revisions.clear();
        self.title_revisions.clear();
        self.search_query.clear();
        self.db_query.clear();
        self.db_props_sheet_open = false;
        self.db_filter_sheet_open = false;
        self.db_sort_sheet_open = false;
        self.db_color_rules_open = false;
        self.db_automations_open = false;
        self.db_import_csv_open = false;
        self.db_create_sheet_open = false;
        self.db_row_confirm_delete = None;
        self.db_form_values.clear();
        self.db_rev = self.db_rev.wrapping_add(1);
        self.db_cached_indices.clear();
        self.move_search_query.clear();
        self.confirm_delete_forever = None;
        self.confirm_empty_trash = false;
        self.new_menu_open = false;
        self.workspace_menu_open = false;
        self.workspaces_sheet_open = false;
        self.page_actions_open = false;
        self.block_menu_open = false;
        self.block_actions_open = false;
        self.active_tab_by_block.clear();
        self.editor_trigger = None;
        self.attachments = snap.attachments;
        self.preview_snapshot_id = None;
        self.comment_reply_to = None;
        self.comment_reply_draft.clear();
        self.ws_delete_confirm.clear();
        self.move_sheet_open = false;
        self.export_sheet_open = false;
        self.history_sheet_open = false;
        self.comments_sheet_open = false;
        self.assistant_open = false;
        self.histories.clear();
        for p in &self.pages {
            self.histories.insert(p.id.clone(), PageHistory::new(64));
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
            let mut values = BTreeMap::new();
            if !status.trim().is_empty() {
                values.insert("status".into(), PropValue::Text(status.trim().to_string()));
            }
            if title.trim().is_empty() {
                self.toast = Some("Row title cannot be empty".into());
                return;
            }
            commands::add_database_row(db, title.trim(), values, now);
            self.db_new_row_title.clear();
            self.persist_meta();
            self.toast = Some("Added row".into());
        }
    }

    pub fn ensure_default_database(&mut self) -> PageId {
        if let Some(db) = self.databases.first() {
            return db.id.clone();
        }
        let db = commands::new_empty_database("Database", "🗄️", now_unix());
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
        self.persist_meta();
        self.toast = Some("Task added".into());
    }

    pub fn toggle_task_done(&mut self, task_id: &str) {
        let mut next_occ = None;
        let mut cancel_rem = false;
        if let Some(t) = self.tasks.iter_mut().find(|t| t.id == task_id) {
            t.toggle_done();
            if t.done {
                cancel_rem = t.reminder_at.take().is_some();
                next_occ = t.next_occurrence(Uuid::new_v4().to_string());
            }
        }
        if cancel_rem {
            crate::platform::android::cancel_native_reminder(&format!("task-{task_id}"));
        }
        if let Some(next) = next_occ {
            self.tasks.push(next);
            self.toast = Some("Completed · next occurrence created".into());
        }
        self.persist_meta();
    }

    pub fn update_task_title(&mut self, task_id: &str, title: &str) {
        if let Some(t) = self.tasks.iter_mut().find(|x| x.id == task_id) {
            t.title = title.to_string();
            self.persist_meta();
        }
    }

    pub fn update_task_notes(&mut self, task_id: &str, notes: &str) {
        if let Some(t) = self.tasks.iter_mut().find(|x| x.id == task_id) {
            t.notes = notes.to_string();
            self.persist_meta();
        }
    }

    pub fn set_task_priority(&mut self, task_id: &str, prio: Priority) {
        if let Some(t) = self.tasks.iter_mut().find(|x| x.id == task_id) {
            t.priority = prio;
            self.persist_meta();
        }
    }

    pub fn set_task_due_date(&mut self, task_id: &str, iso: &str) {
        let clean = iso.trim();
        if let Some(t) = self.tasks.iter_mut().find(|x| x.id == task_id) {
            t.due_date = if clean.is_empty() {
                None
            } else {
                Some(clean.to_string())
            };
            self.persist_meta();
        }
    }

    pub fn set_task_repeat(&mut self, task_id: &str, repeat: Recurrence) {
        if let Some(t) = self.tasks.iter_mut().find(|x| x.id == task_id) {
            t.repeat = repeat;
            self.persist_meta();
        }
    }

    pub fn set_task_reminder_in(&mut self, task_id: &str, delay_secs: i64) {
        let rem_id = format!("task-{task_id}");
        if delay_secs <= 0 {
            if let Some(t) = self.tasks.iter_mut().find(|x| x.id == task_id) {
                t.reminder_at = None;
            }
            crate::platform::android::cancel_native_reminder(&rem_id);
            self.persist_meta();
            self.toast = Some("Reminder cleared".into());
            return;
        }
        let trigger = now_unix() + delay_secs;
        let title = if let Some(t) = self.tasks.iter_mut().find(|x| x.id == task_id) {
            t.reminder_at = Some(trigger);
            t.title.clone()
        } else {
            return;
        };
        let native_ok = crate::platform::android::schedule_native_reminder(
            &rem_id,
            &format!("Task: {title}"),
            "Scheduled reminder from Meteon",
            trigger,
        );
        self.notifications.push(NotificationItem {
            id: format!("rem-{rem_id}-{trigger}"),
            title: format!("Reminder: {title}"),
            body: "Scheduled local reminder".into(),
            page_id: None,
            due_at: trigger,
            read: false,
            archived: false,
        });
        self.persist_meta();
        self.toast = Some(if native_ok {
            "OS reminder scheduled".into()
        } else {
            "In-app reminder saved".into()
        });
    }

    pub fn add_task_subtask(&mut self, task_id: &str) {
        let sub = self.task_subtask_draft.clone();
        if add_subtask(&mut self.tasks, task_id, &sub) {
            self.task_subtask_draft.clear();
            self.persist_meta();
        }
    }

    pub fn toggle_task_subtask(&mut self, task_id: &str, idx: usize) {
        if toggle_subtask(&mut self.tasks, task_id, idx) {
            self.persist_meta();
        }
    }

    pub fn delete_task_subtask(&mut self, task_id: &str, idx: usize) {
        if delete_subtask(&mut self.tasks, task_id, idx) {
            self.persist_meta();
        }
    }

    pub fn delete_task_cmd(&mut self, task_id: &str) {
        crate::platform::android::cancel_native_reminder(&format!("task-{task_id}"));
        if delete_task(&mut self.tasks, task_id) {
            self.selected_task_id = None;
            self.task_confirm_delete = None;
            self.persist_meta();
            self.toast = Some("Task deleted".into());
        }
    }

    pub fn open_or_create_journal_for(&mut self, iso_date: &str) -> PageId {
        self.journal_date = iso_date.to_string();
        if let Some(id) = self
            .pages
            .iter()
            .find(|p| p.daily_date.as_deref() == Some(iso_date) && p.trashed_at.is_none())
            .map(|p| p.id.clone())
        {
            self.navigate(Route::Page(id.clone()));
            return id;
        }
        let doc = BlockDoc {
            blocks: vec![
                Block::new(BlockKind::Heading2, "Priorities"),
                Block::new(BlockKind::Todo, ""),
                Block::new(BlockKind::Heading2, "Notes"),
                Block::new(BlockKind::Paragraph, ""),
            ],
        };
        let id = self.create_page(&format!("{iso_date} Journal"), Some("📓"), doc);
        if let Some(p) = self.pages.iter_mut().find(|p| p.id == id) {
            p.daily_date = Some(iso_date.to_string());
            p.kind = PageKind::Journal;
        }
        self.persist_meta();
        id
    }

    pub fn create_inbox_reminder(&mut self) {
        let title = self.reminder_draft_title.trim().to_string();
        if title.is_empty() {
            self.toast = Some("Reminder title required".into());
            return;
        }
        let body = self.reminder_draft_body.trim().to_string();
        let delay = match self.reminder_delay_idx {
            0 => 60_i64,
            1 => 900_i64,
            2 => 3600_i64,
            _ => 86_400_i64,
        };
        let trigger = now_unix() + delay;
        let id = format!("inbox-rem-{}", Uuid::new_v4());
        let native_ok = crate::platform::android::schedule_native_reminder(
            &id,
            &title,
            if body.is_empty() {
                "Local reminder from Meteon"
            } else {
                &body
            },
            trigger,
        );
        self.notifications.push(NotificationItem {
            id,
            title,
            body: if body.is_empty() {
                "Scheduled local reminder".into()
            } else {
                body
            },
            page_id: None,
            due_at: trigger,
            read: false,
            archived: false,
        });
        self.reminder_draft_title.clear();
        self.reminder_draft_body.clear();
        self.inbox_new_reminder_open = false;
        self.persist_meta();
        self.toast = Some(if native_ok {
            "Reminder scheduled".into()
        } else {
            "In-app reminder saved".into()
        });
    }

    pub fn mark_notification_read(&mut self, id: &str) {
        if let Some(n) = self.notifications.iter_mut().find(|x| x.id == id) {
            n.read = true;
            self.persist_meta();
        }
    }

    pub fn mark_all_notifications_read(&mut self) {
        for n in &mut self.notifications {
            n.read = true;
        }
        self.persist_meta();
    }

    pub fn toggle_notification_archived(&mut self, id: &str) {
        if let Some(n) = self.notifications.iter_mut().find(|x| x.id == id) {
            n.archived = !n.archived;
            self.persist_meta();
        }
    }

    pub fn delete_notification(&mut self, id: &str) {
        crate::platform::android::cancel_native_reminder(id);
        self.notifications.retain(|x| x.id != id);
        self.persist_meta();
    }

    pub fn sync_inbox_from_tasks(&mut self) {
        let added = sync_overdue_notifications(
            &self.tasks,
            &mut self.notifications,
            &today_iso(),
            now_unix(),
        );
        if added > 0 {
            self.persist_meta();
        }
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

    pub fn canvas_add_node(&mut self, kind: &str, text: &str) {
        let count = self.canvas_doc.nodes.len() as f32;
        let x = 16.0 + (count % 2.0) * 188.0;
        let y = 16.0 + (count / 2.0).floor() * 116.0;
        let id = self.canvas_doc.add_node(kind, text, x, y);
        self.selected_canvas_node_id = Some(id);
        self.persist_meta();
    }

    pub fn canvas_connect(&mut self, from: &str, to: &str) {
        self.canvas_doc.connect(from, to, None);
        self.persist_meta();
        self.toast = Some("Cards linked".into());
    }

    pub fn mindmap_add_child_from_draft(&mut self) {
        let txt = self.mindmap_new_text.trim().to_string();
        if txt.is_empty() {
            return;
        }
        let parent = self
            .selected_mindmap_node_id
            .clone()
            .unwrap_or_else(|| "root".into());
        if let Some(mm) = self.mindmaps.first_mut() {
            let color = match mm.nodes.len() % 4 {
                0 => "#2783DE",
                1 => "#448361",
                2 => "#D9730D",
                _ => "#E56458",
            };
            mm.add_child(&parent, Uuid::new_v4().to_string(), txt, color.into());
        }
        self.mindmap_new_text.clear();
        self.persist_meta();
    }

    pub fn mindmap_toggle_collapse(&mut self, id: &str) {
        if let Some(mm) = self.mindmaps.first_mut() {
            mm.toggle_collapsed(id);
            self.persist_meta();
        }
    }

    pub fn mindmap_export_to_canvas(&mut self) {
        if let Some(mm) = self.mindmaps.first() {
            self.canvas_doc = mm.to_canvas_doc();
            self.persist_meta();
            self.toast = Some("Exported mind map to Canvas".into());
            self.navigate(Route::Canvas("default".into()));
        }
    }

    pub fn rename_tag_cmd(&mut self, old_tag: &str, new_tag: &str) {
        let clean = new_tag.trim().trim_start_matches('#').to_string();
        if clean.is_empty() {
            return;
        }
        let changed = meteon_core::import_export::rename_tag(&mut self.pages, old_tag, &clean);
        if changed > 0 {
            self.selected_tag = Some(clean.clone());
            self.tag_rename_draft = clean;
            self.persist_meta();
            self.toast = Some(format!("Updated {changed} pages"));
        }
    }

    pub fn delete_tag_cmd(&mut self, tag: &str) {
        let changed = meteon_core::import_export::delete_tag(&mut self.pages, tag);
        if changed > 0 {
            self.selected_tag = None;
            self.tag_rename_draft.clear();
            self.persist_meta();
            self.toast = Some(format!("Removed from {changed} pages"));
        }
    }

    pub fn pdf_create_or_open_from_draft(&mut self) {
        let name = self.pdf_new_name.trim().to_string();
        if name.is_empty() {
            return;
        }
        let mut doc = meteon_core::pdf_notes::PdfAnnotationDoc::load(&self.vault_dir, &name);
        if doc.page_count == 0 {
            doc.page_count = 1;
        }
        if let Err(e) = doc.save(&self.vault_dir) {
            self.toast = Some(format!("Could not save PDF note: {e}"));
            return;
        }
        self.active_pdf_path = Some(name);
        self.pdf_new_name.clear();
        self.toast = Some("PDF note saved".into());
    }

    pub fn pdf_add_highlight(&mut self, rel: &str) {
        let q = self.pdf_hl_quote.trim().to_string();
        if q.is_empty() {
            return;
        }
        let mut doc = meteon_core::pdf_notes::PdfAnnotationDoc::load(&self.vault_dir, rel);
        doc.highlights.push(meteon_core::pdf_notes::PdfHighlight {
            id: Uuid::new_v4().to_string(),
            page_index: 0,
            quote: q,
            note: self.pdf_hl_note.trim().to_string(),
            color: "#FDE68A".into(),
            rect: [0.1, 0.1, 0.6, 0.05],
            created_at: now_unix(),
        });
        if doc.save(&self.vault_dir).is_ok() {
            self.pdf_hl_quote.clear();
            self.pdf_hl_note.clear();
            self.toast = Some("Highlight saved".into());
        }
    }

    pub fn pdf_delete_highlight(&mut self, rel: &str, id: &str) {
        let mut doc = meteon_core::pdf_notes::PdfAnnotationDoc::load(&self.vault_dir, rel);
        doc.highlights.retain(|h| h.id != id);
        let _ = doc.save(&self.vault_dir);
    }

    pub fn pdf_add_sticky(&mut self, rel: &str) {
        let txt = self.pdf_sticky_draft.trim().to_string();
        if txt.is_empty() {
            return;
        }
        let mut doc = meteon_core::pdf_notes::PdfAnnotationDoc::load(&self.vault_dir, rel);
        doc.sticky_notes
            .push(meteon_core::pdf_notes::PdfStickyNote {
                id: Uuid::new_v4().to_string(),
                page_index: 0,
                x: 0.2,
                y: 0.25,
                text: txt,
                color: "#BFDBFE".into(),
            });
        if doc.save(&self.vault_dir).is_ok() {
            self.pdf_sticky_draft.clear();
            self.toast = Some("Sticky note saved".into());
        }
    }

    pub fn pdf_delete_sticky(&mut self, rel: &str, id: &str) {
        let mut doc = meteon_core::pdf_notes::PdfAnnotationDoc::load(&self.vault_dir, rel);
        doc.sticky_notes.retain(|x| x.id != id);
        let _ = doc.save(&self.vault_dir);
    }

    pub fn pdf_add_page_text(&mut self, rel: &str) {
        let body = self.pdf_page_text_draft.trim().to_string();
        if body.is_empty() {
            return;
        }
        let mut doc = meteon_core::pdf_notes::PdfAnnotationDoc::load(&self.vault_dir, rel);
        doc.extracted_pages.push(body);
        doc.page_count = doc.extracted_pages.len();
        if doc.save(&self.vault_dir).is_ok() {
            self.pdf_page_text_draft.clear();
            self.toast = Some("Page text indexed".into());
        }
    }

    pub fn save_ai_provider_config(&mut self) {
        let p = self.selected_ai_provider;
        let cfg = ProviderConfig {
            api_key: self.ai_key_draft.trim().to_string(),
            model: self.ai_model_draft.trim().to_string(),
            base_url: p.default_base_url().to_string(),
        };
        self.assistant.set_config(p, cfg.clone());
        self.assistant.model = self.ai_model_draft.trim().to_string();
        let mut secrets = load_provider_secrets(&self.config_dir);
        if cfg.api_key.is_empty() {
            secrets.remove(p.id());
        } else {
            secrets.insert(p.id().to_string(), cfg.api_key);
        }
        if let Err(e) = save_provider_secrets(&self.config_dir, &secrets) {
            self.last_save_error = Some(format!("Could not save provider key: {e}"));
        }
        self.persist_meta();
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

    pub fn bump_block_rev(&mut self, block_id: &str) {
        let entry = self
            .block_revisions
            .entry(block_id.to_string())
            .or_insert(0);
        *entry += 1;
    }

    fn bump_all_block_revs(&mut self, page_id: &str) {
        if let Some(doc) = self.docs.get(page_id) {
            let ids: Vec<String> = doc.blocks.iter().map(|b| b.id.clone()).collect();
            for id in ids {
                self.bump_block_rev(&id);
            }
        }
        let te = self.title_revisions.entry(page_id.to_string()).or_insert(0);
        *te += 1;
    }

    fn record_page_history(&mut self, page_id: &str, coalesce_typing: bool) {
        let title = self
            .pages
            .iter()
            .find(|p| p.id == page_id)
            .map(|p| p.title.clone())
            .unwrap_or_default();
        if let Some(doc) = self.docs.get(page_id).cloned() {
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            self.histories
                .entry(page_id.to_string())
                .or_insert_with(|| PageHistory::new(64))
                .record_edit(title, doc, now_ms, coalesce_typing);
        }
    }

    pub fn push_editor_history(&mut self, page_id: &str) {
        self.record_page_history(page_id, false);
    }

    pub fn can_undo_page(&self, page_id: &str) -> bool {
        self.histories.get(page_id).is_some_and(|h| h.can_undo())
    }

    pub fn can_redo_page(&self, page_id: &str) -> bool {
        self.histories.get(page_id).is_some_and(|h| h.can_redo())
    }

    pub fn undo_page(&mut self, page_id: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        let Some(cur_doc) = self.docs.get(page_id).cloned() else {
            return;
        };
        let cur_title = self
            .pages
            .iter()
            .find(|p| p.id == page_id)
            .map(|p| p.title.clone())
            .unwrap_or_default();
        if let Some(hist) = self.histories.get_mut(page_id)
            && let Some(prev) = hist.undo(HistoryEntry {
                title: cur_title,
                doc: cur_doc,
            })
        {
            if let Some(p) = self.pages.iter_mut().find(|p| p.id == page_id) {
                p.title = prev.title;
            }
            self.docs.insert(page_id.to_string(), prev.doc);
            self.bump_all_block_revs(page_id);
            self.persist_page(page_id);
        }
    }

    pub fn redo_page(&mut self, page_id: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        let Some(cur_doc) = self.docs.get(page_id).cloned() else {
            return;
        };
        let cur_title = self
            .pages
            .iter()
            .find(|p| p.id == page_id)
            .map(|p| p.title.clone())
            .unwrap_or_default();
        if let Some(hist) = self.histories.get_mut(page_id)
            && let Some(next) = hist.redo(HistoryEntry {
                title: cur_title,
                doc: cur_doc,
            })
        {
            if let Some(p) = self.pages.iter_mut().find(|p| p.id == page_id) {
                p.title = next.title;
            }
            self.docs.insert(page_id.to_string(), next.doc);
            self.bump_all_block_revs(page_id);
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
        self.persist_meta();
    }

    pub fn start_new_chat(&mut self) {
        let title = format!("Chat {}", self.local_chats.len() + 1);
        self.local_chats.push(title);
        self.persist_meta();
        self.chats_sheet_open = false;
        self.assistant_open = true;
    }

    pub fn duplicate_page(&mut self, page_id: &str) {
        match commands::duplicate_page(
            &mut self.pages,
            &mut self.docs,
            &mut self.databases,
            page_id,
            now_unix(),
        ) {
            Ok(new_id) => {
                self.histories.insert(new_id.clone(), PageHistory::new(64));
                self.persist_page(&new_id);
                self.navigate(Route::Page(new_id));
                self.toast = Some("Page duplicated".into());
            }
            Err(e) => self.toast = Some(e.0),
        }
    }

    pub fn move_page_cmd(&mut self, page_id: &str, new_parent_id: Option<&str>) {
        match commands::move_page(&mut self.pages, page_id, new_parent_id) {
            Ok(()) => {
                self.persist_meta();
                self.move_sheet_open = false;
                self.move_search_query.clear();
                self.toast = Some("Page moved".into());
            }
            Err(e) => self.toast = Some(e.0),
        }
    }

    pub fn trash_page_cmd(&mut self, page_id: &str) {
        match commands::trash_page_subtree(&mut self.pages, page_id, now_unix()) {
            Ok(ids) => {
                self.persist_meta();
                self.flush_saves();
                self.page_actions_open = false;
                self.toast = Some(if ids.len() > 1 {
                    format!("Moved {} pages to Trash", ids.len())
                } else {
                    "Moved to Trash".into()
                });
                self.go_back();
            }
            Err(e) => self.toast = Some(e.0),
        }
    }

    pub fn restore_page_cmd(&mut self, page_id: &str) {
        match commands::restore_page_subtree(&mut self.pages, page_id) {
            Ok(ids) => {
                for id in &ids {
                    self.persist_page(id);
                }
                self.flush_saves();
                self.toast = Some("Restored from Trash".into());
            }
            Err(e) => self.toast = Some(e.0),
        }
    }

    pub fn delete_page_forever_cmd(&mut self, page_id: &str) {
        match commands::delete_page_forever(
            &self.vault_dir,
            &mut self.pages,
            &mut self.docs,
            &mut self.snapshots,
            &mut self.databases,
            page_id,
        ) {
            Ok(_) => {
                self.confirm_delete_forever = None;
                self.histories.remove(page_id);
                self.persist_meta();
                self.flush_saves();
                self.toast = Some("Deleted permanently".into());
            }
            Err(e) => self.last_save_error = Some(e.0),
        }
    }

    pub fn empty_trash_cmd(&mut self) {
        match commands::empty_trash(
            &self.vault_dir,
            &mut self.pages,
            &mut self.docs,
            &mut self.snapshots,
            &mut self.databases,
        ) {
            Ok(n) => {
                self.confirm_empty_trash = false;
                self.persist_meta();
                self.flush_saves();
                self.toast = Some(format!("Emptied Trash ({n} deleted)"));
            }
            Err(e) => self.last_save_error = Some(e.0),
        }
    }

    pub fn set_page_locked_cmd(&mut self, page_id: &str, locked: bool) {
        match commands::set_page_locked(&mut self.pages, page_id, locked, now_unix()) {
            Ok(()) => self.persist_meta(),
            Err(e) => self.toast = Some(e.0),
        }
    }

    pub fn set_page_icon_cmd(&mut self, page_id: &str, icon: Option<String>) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        if let Some(m) = self.pages.iter_mut().find(|x| x.id == page_id) {
            m.icon = icon;
        }
        self.persist_page(page_id);
    }

    pub fn set_page_cover_cmd(&mut self, page_id: &str, cover: Option<String>) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        if let Some(m) = self.pages.iter_mut().find(|x| x.id == page_id) {
            m.cover = cover;
        }
        self.persist_page(page_id);
    }

    pub fn toggle_page_favorite_cmd(&mut self, page_id: &str) {
        if let Some(m) = self.pages.iter_mut().find(|x| x.id == page_id) {
            m.favorite = !m.favorite;
        }
        self.persist_meta();
    }

    pub fn rename_page_cmd(&mut self, page_id: &str, new_title: String) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, true);
        if let Err(e) = commands::rename_page(&mut self.pages, page_id, &new_title, now_unix()) {
            self.toast = Some(e.0);
            return;
        }
        self.persist_page(page_id);
    }

    pub fn focus_first_block(&mut self, page_id: &str) {
        if let Some(first_id) = self
            .docs
            .get(page_id)
            .and_then(|d| d.blocks.first())
            .map(|b| b.id.clone())
        {
            self.focused_block_id = Some(first_id.clone());
            self.pending_focus_block_id = Some(first_id);
            self.focused_block_index = Some(0);
        }
    }

    pub fn insert_block(&mut self, page_id: &str, block: Block) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        let doc = self.docs.entry(page_id.to_string()).or_default();
        let insert_idx = self
            .focused_block_id
            .as_deref()
            .and_then(|fid| doc.blocks.iter().position(|b| b.id == fid))
            .or(self.focused_block_index)
            .map(|i| (i + 1).min(doc.blocks.len()))
            .unwrap_or(doc.blocks.len());
        let new_id = block.id.clone();
        doc.blocks.insert(insert_idx, block);
        self.focused_block_index = Some(insert_idx);
        self.focused_block_id = Some(new_id.clone());
        self.pending_focus_block_id = Some(new_id);
        self.persist_page(page_id);
    }

    pub fn update_block_text_by_id(&mut self, page_id: &str, block_id: &str, val: String) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, true);
        let mut sync_source: Option<String> = None;
        let mut shortcut_fired = false;
        let next_trigger;
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(pos) = doc.blocks.iter().position(|b| b.id == block_id)
        {
            if doc.blocks[pos].kind == BlockKind::Paragraph
                && let Some((new_kind, rest, checked)) = commands::apply_block_shortcut(&val)
            {
                doc.blocks[pos].kind = new_kind;
                doc.blocks[pos].text = rest;
                doc.blocks[pos].checked = checked;
                shortcut_fired = true;
            } else {
                doc.blocks[pos].text = val.clone();
            }
            if doc.blocks[pos].kind == BlockKind::SyncedBlock {
                sync_source = Some(
                    doc.blocks[pos]
                        .target_id
                        .clone()
                        .unwrap_or_else(|| doc.blocks[pos].id.clone()),
                );
            }
            next_trigger = commands::detect_editor_trigger(&doc.blocks[pos].text);
            self.focused_block_index = Some(pos);
            self.focused_block_id = Some(block_id.to_string());
        } else {
            return;
        }
        self.editor_trigger = next_trigger;
        if shortcut_fired {
            self.bump_block_rev(block_id);
        }
        if let Some(src_id) = sync_source {
            let new_text = self
                .docs
                .get(page_id)
                .and_then(|d| d.blocks.iter().find(|b| b.id == block_id))
                .map(|b| b.text.clone())
                .unwrap_or_default();
            let updated = commands::sync_block_text(&mut self.docs, &src_id, &new_text);
            let mut touched_pages = std::collections::BTreeSet::new();
            for (pid, bid) in updated {
                if pid != page_id || bid != block_id {
                    self.bump_block_rev(&bid);
                }
                touched_pages.insert(pid);
            }
            for pid in touched_pages {
                self.persist_page(&pid);
            }
        } else {
            self.persist_page(page_id);
        }
    }

    pub fn split_block_by_id(
        &mut self,
        page_id: &str,
        block_id: &str,
        split_byte: usize,
    ) -> String {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return self
                .docs
                .get(page_id)
                .and_then(|d| d.blocks.iter().find(|b| b.id == block_id))
                .map(|b| b.text.clone())
                .unwrap_or_default();
        }
        self.record_page_history(page_id, false);
        let mut left_text = String::new();
        let outcome = if let Some(doc) = self.docs.get_mut(page_id) {
            let res = commands::split_block_at(doc, block_id, split_byte);
            left_text = doc
                .blocks
                .iter()
                .find(|b| b.id == block_id)
                .map(|b| b.text.clone())
                .unwrap_or_default();
            res
        } else {
            return left_text;
        };
        if let Ok(out) = outcome {
            for id in &out.changed_block_ids {
                self.bump_block_rev(id);
            }
            self.focused_block_id = Some(out.focus_block_id.clone());
            self.pending_focus_block_id = Some(out.focus_block_id);
            self.persist_page(page_id);
        }
        left_text
    }

    pub fn backspace_block_by_id(&mut self, page_id: &str, block_id: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        let outcome = if let Some(doc) = self.docs.get_mut(page_id) {
            commands::backspace_at_start(doc, block_id)
        } else {
            return;
        };
        if let Ok(out) = outcome {
            for id in &out.changed_block_ids {
                self.bump_block_rev(id);
            }
            self.focused_block_id = Some(out.focus_block_id.clone());
            self.pending_focus_block_id = Some(out.focus_block_id);
            self.persist_page(page_id);
        }
    }

    pub fn delete_block_by_id(&mut self, page_id: &str, block_id: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        let outcome = if let Some(doc) = self.docs.get_mut(page_id) {
            commands::delete_block(doc, block_id)
        } else {
            return;
        };
        if let Ok(out) = outcome {
            for id in &out.changed_block_ids {
                self.bump_block_rev(id);
            }
            self.focused_block_id = Some(out.focus_block_id.clone());
            self.pending_focus_block_id = Some(out.focus_block_id);
            self.persist_page(page_id);
        }
    }

    pub fn toggle_todo_by_id(&mut self, page_id: &str, block_id: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id)
        {
            blk.checked = !blk.checked;
            self.persist_page(page_id);
        }
    }

    pub fn toggle_block_mark_cmd(&mut self, page_id: &str, block_id: &str, marker: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        let updated = if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id)
        {
            let trimmed = blk.text.trim();
            if trimmed.len() >= marker.len() * 2
                && trimmed.starts_with(marker)
                && trimmed.ends_with(marker)
            {
                blk.text = trimmed[marker.len()..trimmed.len() - marker.len()].to_string();
            } else {
                blk.text = format!("{marker}{}{marker}", blk.text);
            }
            true
        } else {
            false
        };
        if updated {
            self.bump_block_rev(block_id);
            self.persist_page(page_id);
        }
    }

    pub fn toggle_expanded_by_id(&mut self, page_id: &str, block_id: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id)
        {
            blk.expanded = !blk.expanded;
            self.persist_page(page_id);
        }
    }

    pub fn move_block_by_id(&mut self, page_id: &str, block_id: &str, delta: isize) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(idx) = doc.blocks.iter().position(|b| b.id == block_id)
        {
            let target = idx as isize + delta;
            if target >= 0 && (target as usize) < doc.blocks.len() {
                doc.blocks.swap(idx, target as usize);
                self.focused_block_index = Some(target as usize);
                self.focused_block_id = Some(block_id.to_string());
                self.bump_all_block_revs(page_id);
                self.persist_page(page_id);
            }
        }
    }

    pub fn indent_block_by_id(&mut self, page_id: &str, block_id: &str, delta: i8) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(idx) = doc.blocks.iter().position(|b| b.id == block_id)
        {
            doc.indent(idx, delta);
            self.persist_page(page_id);
        }
    }

    pub fn active_block_id(&self, page_id: &str) -> Option<String> {
        let doc = self.docs.get(page_id)?;
        if let Some(fid) = &self.focused_block_id
            && doc.blocks.iter().any(|b| &b.id == fid)
        {
            return Some(fid.clone());
        }
        if let Some(i) = self.focused_block_index
            && let Some(b) = doc.blocks.get(i)
        {
            return Some(b.id.clone());
        }
        doc.blocks.last().map(|b| b.id.clone())
    }

    pub fn update_block_text(&mut self, page_id: &str, idx: usize, val: String) {
        if let Some(id) = self
            .docs
            .get(page_id)
            .and_then(|d| d.blocks.get(idx))
            .map(|b| b.id.clone())
        {
            self.update_block_text_by_id(page_id, &id, val);
        }
    }

    pub fn toggle_todo_block(&mut self, page_id: &str, idx: usize) {
        if let Some(id) = self
            .docs
            .get(page_id)
            .and_then(|d| d.blocks.get(idx))
            .map(|b| b.id.clone())
        {
            self.toggle_todo_by_id(page_id, &id);
        }
    }

    pub fn move_block(&mut self, page_id: &str, idx: usize, delta: isize) {
        if let Some(id) = self
            .docs
            .get(page_id)
            .and_then(|d| d.blocks.get(idx))
            .map(|b| b.id.clone())
        {
            self.move_block_by_id(page_id, &id, delta);
        }
    }

    pub fn add_db_row(&mut self, db_id: &str, title: &str) {
        if let Some(idx) = self.databases.iter().position(|d| d.id == db_id) {
            self.add_database_row(idx, title, "");
        }
    }

    pub fn set_db_layout(&mut self, db_id: &str, layout: meteon_core::database::DatabaseViewKind) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            db.active_view = layout;
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn bump_db_rev(&mut self, db_id: &str) {
        self.db_rev = self.db_rev.wrapping_add(1);
        self.refresh_db_cache(db_id);
    }

    pub fn refresh_db_cache(&mut self, db_id: &str) {
        let idx = self
            .databases
            .iter()
            .find(|d| d.id == db_id)
            .or_else(|| self.databases.first())
            .map(|d| {
                d.filtered_sorted_indices(
                    &self.db_query,
                    &self.databases,
                    &self.prefs.profile.display_name,
                )
            })
            .unwrap_or_default();
        self.db_cache_key = (db_id.to_string(), self.db_rev, self.db_query.clone());
        self.db_cached_indices = idx;
    }

    pub fn db_filtered_indices_readonly(&self, db_id: &str) -> Vec<usize> {
        if self.db_cache_key.0 == db_id
            && self.db_cache_key.1 == self.db_rev
            && self.db_cache_key.2 == self.db_query
        {
            return self.db_cached_indices.clone();
        }
        self.databases
            .iter()
            .find(|d| d.id == db_id)
            .or_else(|| self.databases.first())
            .map(|d| {
                d.filtered_sorted_indices(
                    &self.db_query,
                    &self.databases,
                    &self.prefs.profile.display_name,
                )
            })
            .unwrap_or_default()
    }

    pub fn set_db_query(&mut self, db_id: &str, query: String) {
        self.db_query = query;
        self.refresh_db_cache(db_id);
    }

    pub fn clear_db_filters_and_query(&mut self, db_id: &str) {
        self.db_query.clear();
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            db.filters.clear();
            db.filter_expr = None;
            db.sorts.clear();
        }
        self.bump_db_rev(db_id);
        self.persist_meta();
    }

    pub fn create_database(&mut self, name: &str) -> String {
        let mut db = commands::new_empty_database(name, "🗄️", now_unix());
        let _ = add_property(&mut db, "Status", PropertyType::Status);
        let id = db.id.clone();
        self.databases.push(db);
        self.bump_db_rev(&id);
        self.persist_meta();
        self.toast = Some("Database created".into());
        id
    }

    pub fn rename_database(&mut self, db_id: &str, name: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && !name.trim().is_empty()
        {
            db.name = name.trim().to_string();
            self.persist_meta();
        }
    }

    pub fn set_db_description(&mut self, db_id: &str, desc: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            db.description = desc.to_string();
            self.persist_meta();
        }
    }

    pub fn set_db_row_open_mode(&mut self, db_id: &str, mode: RowOpenMode) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            db.row_open_mode = mode;
            self.persist_meta();
        }
    }

    pub fn add_db_row_open_peek(&mut self, db_id: &str, title: &str) -> Option<String> {
        let now = now_unix();
        let pos =
            self.databases
                .iter()
                .position(|d| d.id == db_id)
                .or(if self.databases.is_empty() {
                    None
                } else {
                    Some(0)
                })?;
        let db = &mut self.databases[pos];
        let row = commands::add_database_row(db, title, BTreeMap::new(), now);
        let rid = row.id;
        self.selected_db_row = Some(rid.clone());
        self.db_row_confirm_delete = None;
        self.bump_db_rev(db_id);
        self.persist_meta();
        Some(rid)
    }

    pub fn add_db_sub_row(&mut self, db_id: &str, parent_row_id: &str, title: &str) {
        let now = now_unix();
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            let row = commands::add_database_row(db, title, BTreeMap::new(), now);
            if let Some(r) = db.rows.iter_mut().find(|x| x.id == row.id) {
                r.parent_row_id = Some(parent_row_id.to_string());
            }
            self.selected_db_row = Some(row.id);
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn set_db_row_title(&mut self, db_id: &str, row_id: &str, title: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            let _ = update_row_title(db, row_id, title, now_unix());
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn set_db_row_value(&mut self, db_id: &str, row_id: &str, prop_id: &str, val: PropValue) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            let fired = set_row_value(db, row_id, prop_id, val, now_unix());
            if fired > 0 {
                self.toast = Some(format!("Automation updated {fired} rule(s)"));
            }
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn toggle_db_relation(
        &mut self,
        db_id: &str,
        row_id: &str,
        prop_id: &str,
        target_id: &str,
    ) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            toggle_relation_link(db, row_id, prop_id, target_id, now_unix());
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn run_db_button(&mut self, db_id: &str, row_id: &str, prop_id: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            if run_button_property(db, row_id, prop_id, now_unix()) {
                self.toast = Some("Button action ran".into());
            } else {
                self.toast = Some("Configure button target first".into());
            }
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn duplicate_db_row(&mut self, db_id: &str, row_id: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && let Some(new_id) = duplicate_row(db, row_id, now_unix())
        {
            self.selected_db_row = Some(new_id);
            self.bump_db_rev(db_id);
            self.persist_meta();
            self.toast = Some("Row duplicated".into());
        }
    }

    pub fn delete_db_row(&mut self, db_id: &str, row_id: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && delete_row(db, row_id)
        {
            self.selected_db_row = None;
            self.db_row_confirm_delete = None;
            self.bump_db_rev(db_id);
            self.persist_meta();
            self.toast = Some("Row deleted".into());
        }
    }

    pub fn submit_db_form(&mut self, db_id: &str) {
        let title = self.db_new_row_title.trim().to_string();
        if title.is_empty() {
            self.toast = Some("Entry title is required".into());
            return;
        }
        let values = std::mem::take(&mut self.db_form_values);
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            commands::add_database_row(db, &title, values, now_unix());
            self.db_new_row_title.clear();
            self.db_form_rev = self.db_form_rev.wrapping_add(1);
            self.bump_db_rev(db_id);
            self.persist_meta();
            self.toast = Some("Entry submitted".into());
        }
    }

    pub fn add_db_property(&mut self, db_id: &str) {
        let name = self.db_new_prop_name.trim().to_string();
        let pt = self.db_new_prop_type;
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            match add_property(db, &name, pt) {
                Ok(_) => {
                    self.db_new_prop_name.clear();
                    self.bump_db_rev(db_id);
                    self.persist_meta();
                    self.toast = Some(format!("Added {} property", pt.label()));
                }
                Err(e) => self.toast = Some(e),
            }
        }
    }

    pub fn delete_db_property(&mut self, db_id: &str, prop_id: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && delete_property(db, prop_id)
        {
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn move_db_property(&mut self, db_id: &str, prop_id: &str, delta: isize) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && move_property(db, prop_id, delta)
        {
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn toggle_db_property_hidden(&mut self, db_id: &str, prop_id: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && let Some(pr) = db.properties.iter_mut().find(|p| p.id == prop_id)
        {
            pr.hidden = !pr.hidden;
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn set_db_property_formula(&mut self, db_id: &str, prop_id: &str, expr: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && let Some(pr) = db.properties.iter_mut().find(|p| p.id == prop_id)
        {
            pr.formula = Some(expr.to_string());
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn add_db_select_option(&mut self, db_id: &str, prop_id: &str, label: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            if let Err(e) = add_select_option(db, prop_id, label, "blue") {
                self.toast = Some(e);
            } else {
                self.bump_db_rev(db_id);
                self.persist_meta();
            }
        }
    }

    pub fn set_db_property_relation(&mut self, db_id: &str, prop_id: &str, target_db_id: &str) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && let Some(pr) = db.properties.iter_mut().find(|p| p.id == prop_id)
        {
            pr.relation_db_id = Some(target_db_id.to_string());
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn set_db_column_total(&mut self, db_id: &str, prop_id: &str, op: Option<RollupOp>) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            if let Some(o) = op {
                db.column_totals.insert(prop_id.to_string(), o);
            } else {
                db.column_totals.remove(prop_id);
            }
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn add_db_filter(&mut self, db_id: &str) {
        let prop_id = if self.db_new_filter_prop.is_empty() {
            "title".to_string()
        } else {
            self.db_new_filter_prop.clone()
        };
        let op = self.db_new_filter_op;
        let value = self.db_new_filter_val.clone();
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            db.filters.push(FilterRule {
                property_id: prop_id,
                op,
                value,
            });
            self.db_new_filter_val.clear();
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn remove_db_filter(&mut self, db_id: &str, idx: usize) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && idx < db.filters.len()
        {
            db.filters.remove(idx);
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn add_db_sort(&mut self, db_id: &str, prop_id: &str, ascending: bool) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            db.sorts.push(SortRule {
                property_id: prop_id.to_string(),
                ascending,
            });
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn toggle_db_sort_dir(&mut self, db_id: &str, idx: usize) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && let Some(sr) = db.sorts.get_mut(idx)
        {
            sr.ascending = !sr.ascending;
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn remove_db_sort(&mut self, db_id: &str, idx: usize) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && idx < db.sorts.len()
        {
            db.sorts.remove(idx);
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn set_db_group_by(&mut self, db_id: &str, prop_id: Option<String>) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            db.group_by = prop_id;
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn set_db_chart_prop(&mut self, db_id: &str, prop_id: Option<String>) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            db.chart_prop_id = prop_id;
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn add_db_color_rule(&mut self, db_id: &str) {
        let eq = self.db_color_eq.trim().to_string();
        if eq.is_empty() {
            self.toast = Some("Enter a matching value".into());
            return;
        }
        let color = self.db_color_name.clone();
        let pid = self.db_color_prop.clone();
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            let prop_id = if pid.is_empty() {
                db.properties
                    .first()
                    .map(|p| p.id.clone())
                    .unwrap_or_else(|| "status".into())
            } else {
                pid
            };
            db.color_rules.push(ColorRule {
                property_id: prop_id,
                equals: eq,
                color,
            });
            self.db_color_eq.clear();
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn remove_db_color_rule(&mut self, db_id: &str, idx: usize) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && idx < db.color_rules.len()
        {
            db.color_rules.remove(idx);
            self.bump_db_rev(db_id);
            self.persist_meta();
        }
    }

    pub fn add_db_automation(&mut self, db_id: &str) {
        let trig = self.db_auto_trigger.trim().to_string();
        let sp = self.db_auto_prop.trim().to_string();
        let sv = self.db_auto_val.trim().to_string();
        if trig.is_empty() || sp.is_empty() {
            self.toast = Some("Trigger status and property id required".into());
            return;
        }
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            db.automations.push(AutomationRule {
                id: format!("auto-{}", uuid::Uuid::new_v4()),
                name: format!("{trig} -> {sp}"),
                trigger_status: trig,
                set_property: sp,
                set_value: sv,
                enabled: true,
            });
            self.db_auto_trigger.clear();
            self.db_auto_prop.clear();
            self.db_auto_val.clear();
            self.persist_meta();
        }
    }

    pub fn set_db_automation_enabled(&mut self, db_id: &str, idx: usize, enabled: bool) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && let Some(a) = db.automations.get_mut(idx)
        {
            a.enabled = enabled;
            self.persist_meta();
        }
    }

    pub fn remove_db_automation(&mut self, db_id: &str, idx: usize) {
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id)
            && idx < db.automations.len()
        {
            db.automations.remove(idx);
            self.persist_meta();
        }
    }

    pub fn shift_db_cal_month(&mut self, delta: i32) {
        let total = self.db_cal_year * 12 + (self.db_cal_month as i32 - 1) + delta;
        self.db_cal_year = total.div_euclid(12);
        self.db_cal_month = (total.rem_euclid(12) + 1) as u32;
    }

    pub fn export_db_csv_to_disk(&mut self, db_id: &str) {
        let Some(db) = self.databases.iter().find(|d| d.id == db_id) else {
            self.toast = Some("Database not found".into());
            return;
        };
        let csv = db.export_csv_with_context(&self.databases, &self.prefs.profile.display_name);
        let safe: String = db
            .name
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let safe = if safe.trim_matches('_').is_empty() {
            "database".to_string()
        } else {
            safe.trim_matches('_').to_string()
        };
        let dir = self.vault_dir.join("exports");
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.toast = Some(format!("CSV export failed: {e}"));
            return;
        }
        let target = dir.join(format!("{safe}.csv"));
        match std::fs::write(&target, csv.as_bytes()) {
            Ok(()) => self.toast = Some(format!("Saved exports/{safe}.csv")),
            Err(e) => self.toast = Some(format!("CSV export failed: {e}")),
        }
    }

    pub fn import_db_csv_draft(&mut self, db_id: &str) {
        let text = self.db_csv_draft.clone();
        if text.trim().is_empty() {
            self.toast = Some("Paste CSV text first".into());
            return;
        }
        if let Some(db) = self.databases.iter_mut().find(|d| d.id == db_id) {
            let added = db.import_csv(&text, now_unix());
            if added == 0 {
                self.toast = Some("No CSV rows found".into());
            } else {
                self.db_csv_draft.clear();
                self.db_import_csv_open = false;
                self.bump_db_rev(db_id);
                self.persist_meta();
                self.toast = Some(format!("Imported {added} row(s)"));
            }
        }
    }

    pub fn parent_breadcrumb(&self, page_id: &str) -> String {
        let Some(page) = self.pages.iter().find(|p| p.id == page_id) else {
            return "Private".into();
        };
        if let Some(pid) = &page.parent_id
            && let Some(parent) = self.pages.iter().find(|p| &p.id == pid)
        {
            return parent.display_title().to_string();
        }
        "Private".into()
    }

    #[cfg(debug_assertions)]
    pub fn export_backup_now(&mut self) {
        self.export_backup_to_disk();
    }

    pub fn send_assistant_confirmed(&mut self) {
        self.confirm_assistant_local_log();
    }

    pub fn copy_text_cmd(&mut self, text: &str) {
        if crate::platform::android::copy_to_clipboard(text) {
            self.toast = Some("Copied to clipboard".into());
        } else {
            self.toast = Some("Clipboard unavailable on this platform".into());
        }
    }

    pub fn set_block_color_cmd(&mut self, page_id: &str, block_id: &str, color: Option<String>) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id)
            && commands::set_block_color(doc, block_id, color, None)
        {
            self.persist_page(page_id);
        }
    }

    pub fn cycle_code_language_cmd(&mut self, page_id: &str, block_id: &str) {
        const LANGS: &[&str] = &["text", "rust", "python", "js", "json", "sh", "sql", "md"];
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id) {
            let cur = doc
                .blocks
                .iter()
                .find(|b| b.id == block_id)
                .and_then(|b| b.language.clone())
                .unwrap_or_else(|| "text".into());
            let idx = LANGS.iter().position(|l| *l == cur).unwrap_or(0);
            let next = LANGS[(idx + 1) % LANGS.len()].to_string();
            if commands::set_block_language(doc, block_id, Some(next)) {
                self.persist_page(page_id);
            }
        }
    }

    pub fn toggle_code_wrap_cmd(&mut self, page_id: &str, block_id: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id) {
            let next = doc
                .blocks
                .iter()
                .find(|b| b.id == block_id)
                .map(|b| !b.wrap)
                .unwrap_or(false);
            if commands::set_code_wrap(doc, block_id, next) {
                self.persist_page(page_id);
            }
        }
    }

    pub fn convert_block_kind_cmd(&mut self, page_id: &str, block_id: &str, kind: BlockKind) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id)
            && commands::convert_block_kind(doc, block_id, kind)
        {
            self.bump_block_rev(block_id);
            self.persist_page(page_id);
        }
    }

    pub fn duplicate_block_cmd(&mut self, page_id: &str, block_id: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(new_id) = commands::duplicate_block_by_id(doc, block_id)
        {
            self.focused_block_id = Some(new_id.clone());
            self.pending_focus_block_id = Some(new_id);
            self.persist_page(page_id);
        }
    }

    pub fn unsync_block_cmd(&mut self, page_id: &str, block_id: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id)
            && commands::unsync_block(doc, block_id)
        {
            self.bump_block_rev(block_id);
            self.persist_page(page_id);
            self.toast = Some("Unsynced block".into());
        }
    }

    pub fn set_block_caption_cmd(&mut self, page_id: &str, block_id: &str, caption: String) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, true);
        if let Some(doc) = self.docs.get_mut(page_id) {
            let cap = if caption.is_empty() {
                None
            } else {
                Some(caption.clone())
            };
            if commands::set_block_caption_alt(doc, block_id, cap, Some(caption)) {
                self.persist_page(page_id);
            }
        }
    }

    pub fn set_block_target_cmd(&mut self, page_id: &str, block_id: &str, target: String) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, true);
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id)
        {
            blk.target_id = if target.trim().is_empty() {
                None
            } else {
                Some(target.trim().to_string())
            };
            self.persist_page(page_id);
        }
    }

    pub fn table_op_cmd(&mut self, page_id: &str, block_id: &str, op: &str, idx: usize) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        let ok = if let Some(doc) = self.docs.get_mut(page_id) {
            match op {
                "add_row" => commands::table_add_row(doc, block_id),
                "rem_row" => commands::table_remove_row(doc, block_id, idx),
                "add_col" => commands::table_add_col(doc, block_id),
                "rem_col" => commands::table_remove_col(doc, block_id, idx),
                "header" => commands::table_toggle_header(doc, block_id),
                "add_tab" => commands::tab_add(doc, block_id),
                "rem_tab" => commands::tab_remove(doc, block_id, idx),
                _ => false,
            }
        } else {
            false
        };
        if ok {
            self.bump_block_rev(block_id);
            self.persist_page(page_id);
        }
    }

    pub fn table_set_cell_cmd(
        &mut self,
        page_id: &str,
        block_id: &str,
        r: usize,
        c: usize,
        val: String,
    ) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, true);
        if let Some(doc) = self.docs.get_mut(page_id)
            && commands::table_set_cell(doc, block_id, r, c, val)
        {
            self.persist_page(page_id);
        }
    }

    pub fn set_page_options_cmd(
        &mut self,
        page_id: &str,
        small_text: Option<bool>,
        full_width: Option<bool>,
        font: Option<Option<meteon_core::model::ReadingFont>>,
    ) {
        match commands::set_page_options(
            &mut self.pages,
            page_id,
            small_text,
            full_width,
            font,
            now_unix(),
        ) {
            Ok(()) => self.persist_meta(),
            Err(e) => self.toast = Some(e.0),
        }
    }

    pub fn apply_trigger_page_link(
        &mut self,
        page_id: &str,
        block_id: &str,
        target_id: &str,
        title: &str,
    ) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id)
        {
            blk.kind = BlockKind::PageLink;
            blk.target_id = Some(target_id.to_string());
            blk.text = title.to_string();
        }
        self.editor_trigger = None;
        self.bump_block_rev(block_id);
        self.persist_page(page_id);
    }

    pub fn apply_trigger_date(&mut self, page_id: &str, block_id: &str, iso: &str) {
        if let Err(e) = commands::ensure_page_editable(&self.pages, page_id) {
            self.toast = Some(e.0);
            return;
        }
        self.record_page_history(page_id, false);
        if let Some(doc) = self.docs.get_mut(page_id)
            && let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id)
        {
            blk.kind = BlockKind::DateMention;
            blk.text = iso.to_string();
        }
        self.editor_trigger = None;
        self.bump_block_rev(block_id);
        self.persist_page(page_id);
    }

    pub fn move_favorite_cmd(&mut self, page_id: &str, delta: i32) {
        if commands::move_favorite_page(&mut self.pages, page_id, delta) {
            self.persist_meta();
        }
    }

    pub fn add_comment_cmd(&mut self, page_id: &str, body: &str) {
        let author = if self.prefs.profile.display_name.trim().is_empty() {
            "You".to_string()
        } else {
            self.prefs.profile.display_name.clone()
        };
        let bid = self.focused_block_id.clone();
        match commands::add_page_comment(&mut self.pages, page_id, &author, body, bid, now_unix()) {
            Ok(_) => {
                self.new_page_comment.clear();
                self.persist_meta();
            }
            Err(e) => self.toast = Some(e.0),
        }
    }

    pub fn reply_comment_cmd(&mut self, page_id: &str, comment_id: &str, body: &str) {
        let author = if self.prefs.profile.display_name.trim().is_empty() {
            "You".to_string()
        } else {
            self.prefs.profile.display_name.clone()
        };
        match commands::reply_to_comment(
            &mut self.pages,
            page_id,
            comment_id,
            &author,
            body,
            now_unix(),
        ) {
            Ok(()) => {
                self.comment_reply_to = None;
                self.comment_reply_draft.clear();
                self.persist_meta();
            }
            Err(e) => self.toast = Some(e.0),
        }
    }

    pub fn delete_comment_cmd(&mut self, page_id: &str, comment_id: &str) {
        match commands::delete_comment(&mut self.pages, page_id, comment_id) {
            Ok(()) => self.persist_meta(),
            Err(e) => self.toast = Some(e.0),
        }
    }

    pub fn toggle_comment_resolved_cmd(&mut self, page_id: &str, comment_id: &str, resolved: bool) {
        match commands::set_comment_resolved(&mut self.pages, page_id, comment_id, resolved) {
            Ok(()) => self.persist_meta(),
            Err(e) => self.toast = Some(e.0),
        }
    }

    pub fn create_local_workspace(&mut self, name: &str) {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            self.toast = Some("Enter a workspace name".into());
            return;
        }
        let slug: String = trimmed
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ' ')
            .collect::<String>()
            .trim()
            .replace(' ', "-")
            .to_lowercase();
        let slug = if slug.is_empty() {
            format!("ws-{}", &Uuid::new_v4().to_string()[..6])
        } else {
            slug
        };
        let target = self.config_dir.join(format!("vault-{slug}"));
        if let Err(e) = std::fs::create_dir_all(&target) {
            self.toast = Some(format!("Could not create workspace: {e}"));
            return;
        }
        self.new_ws_name.clear();
        self.switch_vault(target);
        self.prefs.profile.workspace_name = trimmed.to_string();
        self.onboarding_complete = true;
        self.onboarding_step = 0;
        self.persist_meta();
        self.flush_saves();
        self.toast = Some(format!("Created workspace '{trimmed}'"));
    }

    pub fn rename_active_workspace(&mut self, name: &str) {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            self.toast = Some("Workspace name cannot be empty".into());
            return;
        }
        self.prefs.profile.workspace_name = trimmed.to_string();
        self.ws_rename_draft.clear();
        self.persist_meta();
        self.toast = Some("Workspace renamed".into());
    }

    pub fn delete_active_workspace_confirmed(&mut self) {
        let name = self.prefs.profile.workspace_name.clone();
        let total = self.registry.recent_vaults.len();
        if let Err(e) = commands::can_delete_workspace(&name, &self.ws_delete_confirm, total) {
            self.toast = Some(e.0);
            return;
        }
        let victim = self.vault_dir.clone();
        let Some(next) = self
            .registry
            .recent_vaults
            .iter()
            .find(|p| **p != victim && p.is_dir())
            .cloned()
        else {
            self.toast = Some("No fallback workspace found".into());
            return;
        };
        self.registry.recent_vaults.retain(|p| *p != victim);
        self.ws_delete_confirm.clear();
        let _ = std::fs::remove_dir_all(&victim);
        self.switch_vault(next);
        self.toast = Some(format!("Deleted workspace '{name}'"));
    }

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
            small_text: false,
            full_width: false,
            font: None,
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
            self.histories.insert(p.id.clone(), PageHistory::new(64));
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
        if self.canvas_doc.nodes.is_empty() {
            let a = self
                .canvas_doc
                .add_node("text", "Local Markdown", 14.0, 14.0);
            let b = self
                .canvas_doc
                .add_node("sticky", "Offline Search", 166.0, 122.0);
            let c = self
                .canvas_doc
                .add_node("text", "Encrypted Vault", 14.0, 218.0);
            self.canvas_doc.resize_node(&a, 156.0, 80.0);
            self.canvas_doc.resize_node(&b, 150.0, 80.0);
            self.canvas_doc.resize_node(&c, 156.0, 80.0);
            self.canvas_doc.set_node_color(&a, Some("#2783DE".into()));
            self.canvas_doc.set_node_color(&b, Some("#D9730D".into()));
            self.canvas_doc.set_node_color(&c, Some("#448361".into()));
            self.canvas_doc.connect(&a, &b, Some("indexes".into()));
            self.canvas_doc.connect(&a, &c, Some("secures".into()));
        }
        if let Some(mm) = self.mindmaps.first_mut()
            && mm.nodes.len() <= 1
        {
            mm.rename_node("root", "Meteon 4.0");
            mm.add_child(
                "root",
                "mm-core".into(),
                "Core Engine".into(),
                "#2783DE".into(),
            );
            mm.add_child(
                "mm-core",
                "mm-md".into(),
                "Markdown Sync".into(),
                "#448361".into(),
            );
            mm.add_child("root", "mm-ui".into(), "Mobile UI".into(), "#D9730D".into());
        }
        if self.flashcards.is_empty() {
            self.flashcards.push(Flashcard {
                id: "dbg-fc1".into(),
                deck: "Architecture".into(),
                question: "How does Meteon prevent partial file corruption?".into(),
                answer: "Write to a temp file, fsync, then atomically rename.".into(),
                interval_days: 0,
                ease: 2.5,
                reps: 0,
                due_at: now - 60,
            });
            self.flashcards.push(Flashcard {
                id: "dbg-fc2".into(),
                deck: "Design".into(),
                question: "What is the minimum Android touch target?".into(),
                answer: "48dp × 48dp".into(),
                interval_days: 3,
                ease: 2.5,
                reps: 1,
                due_at: now + 86_400,
            });
        }
        // Add a wiki-link between two seeded pages so Graph shows live edges
        if let Some(d) = self.docs.get_mut("dbg-welcome") {
            d.blocks.push(Block::new(
                BlockKind::Paragraph,
                "See [[To do list]] and [[Design notes]] for details.",
            ));
        }
        let sample_pdf = meteon_core::pdf_notes::PdfAnnotationDoc {
            pdf_rel_path: "Papers/Local-First.pdf".into(),
            page_count: 2,
            extracted_pages: vec![
                "Plain Markdown files ensure long-term durability without lock-in.".into(),
                "Atomic sidecar JSON stores highlights and sticky notes offline.".into(),
            ],
            highlights: vec![meteon_core::pdf_notes::PdfHighlight {
                id: "dbg-h1".into(),
                page_index: 0,
                quote: "long-term durability".into(),
                note: "Core design invariant".into(),
                color: "#FDE68A".into(),
                rect: [0.1, 0.2, 0.5, 0.05],
                created_at: now,
            }],
            sticky_notes: vec![meteon_core::pdf_notes::PdfStickyNote {
                id: "dbg-s1".into(),
                page_index: 1,
                x: 0.4,
                y: 0.3,
                text: "Verify offline search snippet".into(),
                color: "#BFDBFE".into(),
            }],
        };
        let _ = sample_pdf.save(&self.vault_dir);
    }
}

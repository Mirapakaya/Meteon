use std::collections::BTreeMap;
use std::path::PathBuf;

use meteon_core::{
    AppPreferences, HomeSection, LocalComment, NotificationItem, PageId, PageKind, PageMeta,
    PageSnapshot, Route, SettingsTab, ThemeMode,
    assistant::{AssistantState, can_share_page_with_ai},
    canvas::CanvasDoc,
    database::{DatabaseDef, DatabaseRow, PropValue, sample_travel_database},
    editor::{Block, BlockDoc, BlockKind, EditorHistory},
    flashcards::{Flashcard, ReviewRating},
    markdown::serialize_blocks_markdown,
    storage::{
        atomic_write_bytes, build_backup, load_preferences, save_page_markdown, save_preferences,
    },
    tasks::{CalendarViewMode, Priority, Recurrence, TaskItem},
    templates::{BuiltinTemplate, TemplateCategory, builtin_templates},
};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AppState {
    pub vault_dir: PathBuf,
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
    pub notifications: Vec<NotificationItem>,
    pub canvas_doc: CanvasDoc,
    pub flashcards: Vec<Flashcard>,
    pub review_revealed: bool,
    pub assistant: AssistantState,
    pub search_query: String,
    pub template_query: String,
    pub template_category: Option<TemplateCategory>,
    pub preview_template_id: Option<&'static str>,
    pub db_query: String,
    pub selected_db_row: Option<String>,
    pub journal_date: String,
    pub journal_query: String,
    pub slash_query: String,
    pub focused_block_index: Option<usize>,
    pub new_task_text: String,
    pub new_page_comment: String,
    pub assistant_draft: String,
    pub status_message: String,
}

impl AppState {
    pub fn load_or_seed() -> Self {
        let vault_dir = crate::platform::android::default_vault_dir();
        let prefs = load_preferences(&vault_dir);
        let now = 1_766_700_000i64;

        let p_welcome = PageMeta {
            id: "p-welcome".into(),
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
            created_at: now - 86_400 * 3,
            updated_at: now - 300,
            last_opened_at: Some(now - 60),
            extra_frontmatter: BTreeMap::new(),
            file_path: Some("Getting Started.md".into()),
            comments: vec![LocalComment {
                id: "c1".into(),
                author: "Local Note".into(),
                body: "All notes stay as plain Markdown on this device.".into(),
                quote: Some("local-first".into()),
                created_at: now - 1200,
                resolved: false,
            }],
        };

        let p_roadmap = PageMeta {
            id: "p-roadmap".into(),
            parent_id: None,
            title: "Personal Roadmap".into(),
            icon: Some("🧭".into()),
            cover: None,
            kind: PageKind::Page,
            tags: vec!["planning".into()],
            favorite: true,
            locked: false,
            encrypted: false,
            archived_at: None,
            trashed_at: None,
            daily_date: None,
            order: 1,
            created_at: now - 86_400 * 2,
            updated_at: now - 900,
            last_opened_at: Some(now - 120),
            extra_frontmatter: BTreeMap::new(),
            file_path: Some("Personal Roadmap.md".into()),
            comments: Vec::new(),
        };

        let p_daily = PageMeta {
            id: "p-daily".into(),
            parent_id: None,
            title: "2026-12-26".into(),
            icon: Some("📅".into()),
            cover: None,
            kind: PageKind::Journal,
            tags: vec!["journal".into()],
            favorite: false,
            locked: false,
            encrypted: false,
            archived_at: None,
            trashed_at: None,
            daily_date: Some("2026-12-26".into()),
            order: 2,
            created_at: now - 3600,
            updated_at: now - 600,
            last_opened_at: Some(now - 600),
            extra_frontmatter: BTreeMap::new(),
            file_path: Some("Journal/2026-12-26.md".into()),
            comments: Vec::new(),
        };

        let mut docs = BTreeMap::new();
        docs.insert(
            "p-welcome".into(),
            BlockDoc {
                blocks: vec![
                    Block::new(BlockKind::Heading1, "Welcome to Meteon"),
                    Block::new(
                        BlockKind::Paragraph,
                        "Your private, Rust-native Android workspace. Everything works offline as plain Markdown files.",
                    ),
                    {
                        let mut b = Block::new(BlockKind::Todo, "Explore offline templates");
                        b.checked = true;
                        b
                    },
                    Block::new(BlockKind::Todo, "Try the Travel Log database views"),
                    Block::new(BlockKind::Callout, "Linked page: [[Personal Roadmap]]"),
                    Block::new(BlockKind::Divider, ""),
                    Block::new(BlockKind::Quote, "Calm tools let your thoughts breathe."),
                ],
            },
        );
        docs.insert(
            "p-roadmap".into(),
            BlockDoc {
                blocks: vec![
                    Block::new(BlockKind::Heading2, "Focus Areas"),
                    Block::new(BlockKind::BulletList, "Deep reading and study notes"),
                    Block::new(BlockKind::BulletList, "Consistent daily journal"),
                    Block::new(BlockKind::Todo, "Review weekly goals"),
                ],
            },
        );
        docs.insert(
            "p-daily".into(),
            BlockDoc {
                blocks: vec![
                    Block::new(BlockKind::Heading2, "Morning Intention"),
                    Block::new(BlockKind::Paragraph, "Focus on what matters most today."),
                    Block::new(BlockKind::Todo, "Complete one deep-work block"),
                ],
            },
        );

        let mut canvas_doc = CanvasDoc::default();
        let n1 = canvas_doc.add_node("text", "Core Ideas", 0.0, 0.0);
        let n2 = canvas_doc.add_node("text", "Research", 240.0, -40.0);
        let n3 = canvas_doc.add_node("text", "Next Steps", 240.0, 110.0);
        canvas_doc.connect(&n1, &n2, Some("explore".into()));
        canvas_doc.connect(&n1, &n3, Some("act".into()));

        Self {
            vault_dir,
            prefs,
            route: Route::Home,
            nav_stack: Vec::new(),
            drawer_open: false,
            slash_sheet_open: false,
            home_customize_open: false,
            assistant_open: false,
            toast: None,
            pages: vec![p_welcome, p_roadmap, p_daily],
            docs,
            histories: BTreeMap::new(),
            snapshots: BTreeMap::new(),
            databases: vec![sample_travel_database(now)],
            tasks: vec![
                TaskItem {
                    id: "t1".into(),
                    page_id: Some("p-welcome".into()),
                    title: "Try all 11 database views".into(),
                    notes: String::new(),
                    done: false,
                    priority: Priority::High,
                    due_date: Some("2026-12-27".into()),
                    start_date: None,
                    repeat: Recurrence::None,
                    reminder_at: None,
                    tags: vec!["workspace".into()],
                    subtasks: vec![
                        ("Check Board view".into(), true),
                        ("Check Chart view".into(), false),
                    ],
                    depends_on: Vec::new(),
                },
                TaskItem {
                    id: "t2".into(),
                    page_id: Some("p-daily".into()),
                    title: "Write evening reflection".into(),
                    notes: String::new(),
                    done: false,
                    priority: Priority::Medium,
                    due_date: Some("2026-12-26".into()),
                    start_date: None,
                    repeat: Recurrence::Daily,
                    reminder_at: None,
                    tags: vec!["journal".into()],
                    subtasks: Vec::new(),
                    depends_on: Vec::new(),
                },
            ],
            calendar_mode: CalendarViewMode::Month,
            notifications: vec![NotificationItem {
                id: "n1".into(),
                title: "Welcome to Meteon".into(),
                body: "Your vault is stored locally and works completely offline.".into(),
                page_id: Some("p-welcome".into()),
                due_at: now,
                read: false,
                archived: false,
            }],
            canvas_doc,
            flashcards: vec![
                Flashcard {
                    id: "f1".into(),
                    deck: "Workspace".into(),
                    question: "Where does Meteon store your notes?".into(),
                    answer: "As plain Markdown files with YAML frontmatter on your device.".into(),
                    interval_days: 0,
                    ease: 2.5,
                    reps: 0,
                    due_at: 0,
                },
                Flashcard {
                    id: "f2".into(),
                    deck: "Privacy".into(),
                    question: "When does Meteon make external network requests?".into(),
                    answer: "Only when you explicitly enable and invoke the optional AI assistant."
                        .into(),
                    interval_days: 0,
                    ease: 2.5,
                    reps: 0,
                    due_at: 0,
                },
            ],
            review_revealed: false,
            assistant: AssistantState::default(),
            search_query: String::new(),
            template_query: String::new(),
            template_category: None,
            preview_template_id: None,
            db_query: String::new(),
            selected_db_row: None,
            journal_date: "2026-12-26".into(),
            journal_query: String::new(),
            slash_query: String::new(),
            focused_block_index: Some(0),
            new_task_text: String::new(),
            new_page_comment: String::new(),
            assistant_draft: String::new(),
            status_message: "Saved locally".into(),
        }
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
            p.last_opened_at = Some(p.updated_at.saturating_add(1));
        }
    }

    pub fn go_back(&mut self) -> bool {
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
        false
    }

    pub fn create_page(&mut self, title: &str, icon: Option<&str>, doc: BlockDoc) -> PageId {
        let id = Uuid::new_v4().to_string();
        let now = 1_766_700_000i64 + (self.pages.len() as i64 * 10);
        let safe_title = if title.trim().is_empty() {
            "Untitled".to_string()
        } else {
            title.trim().to_string()
        };
        let meta = PageMeta {
            id: id.clone(),
            parent_id: None,
            title: safe_title.clone(),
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
            file_path: Some(format!(
                "{}.md",
                meteon_core::storage::safe_filename(&safe_title)
            )),
            comments: Vec::new(),
        };
        self.docs.insert(id.clone(), doc);
        self.pages.push(meta);
        self.persist_page(&id);
        self.navigate(Route::Page(id.clone()));
        self.toast = Some(format!("Created \"{safe_title}\""));
        id
    }

    pub fn create_from_template(&mut self, tpl: &BuiltinTemplate) {
        self.create_page(tpl.title, Some(tpl.icon), tpl.build_doc());
        self.preview_template_id = None;
    }

    pub fn persist_page(&mut self, page_id: &str) {
        if let Some(meta) = self.pages.iter().find(|p| p.id == page_id) {
            let md = self
                .docs
                .get(page_id)
                .map(serialize_blocks_markdown)
                .unwrap_or_default();
            match save_page_markdown(&self.vault_dir, meta, &md) {
                Ok(_) => {
                    self.status_message = "Saved locally".into();
                    let title = meta.title.clone();
                    self.snapshots
                        .entry(page_id.to_string())
                        .or_default()
                        .push(PageSnapshot {
                            id: Uuid::new_v4().to_string(),
                            saved_at: 1_766_700_000,
                            title,
                            markdown: md,
                        });
                }
                Err(e) => self.status_message = format!("Save error: {e}"),
            }
        }
    }

    pub fn persist_prefs(&mut self) {
        let _ = save_preferences(&self.vault_dir, &self.prefs);
    }

    pub fn push_editor_history(&mut self, page_id: &str) {
        if let Some(doc) = self.docs.get(page_id).cloned() {
            self.histories
                .entry(page_id.to_string())
                .or_insert_with(|| EditorHistory::new(60))
                .push(doc);
        }
    }

    pub fn undo_page(&mut self, page_id: &str) {
        if let (Some(hist), Some(cur)) = (
            self.histories.get_mut(page_id),
            self.docs.get(page_id).cloned(),
        ) && let Some(prev) = hist.undo(cur)
        {
            self.docs.insert(page_id.to_string(), prev);
            self.persist_page(page_id);
        }
    }

    pub fn redo_page(&mut self, page_id: &str) {
        if let (Some(hist), Some(cur)) = (
            self.histories.get_mut(page_id),
            self.docs.get(page_id).cloned(),
        ) && let Some(next) = hist.redo(cur)
        {
            self.docs.insert(page_id.to_string(), next);
            self.persist_page(page_id);
        }
    }

    pub fn toggle_home_section(&mut self, section: HomeSection) {
        if self.prefs.hidden_home_sections.contains(&section) {
            self.prefs.hidden_home_sections.retain(|s| *s != section);
        } else {
            self.prefs.hidden_home_sections.push(section);
        }
        self.persist_prefs();
    }

    pub fn is_home_section_shown(&self, section: HomeSection) -> bool {
        !self.prefs.hidden_home_sections.contains(&section)
    }

    pub fn set_theme(&mut self, mode: ThemeMode) {
        self.prefs.theme = mode;
        self.persist_prefs();
    }

    pub fn export_backup_to_disk(&mut self) {
        match build_backup(&self.vault_dir, &self.prefs, 1_766_700_000) {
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

    pub fn add_database_row(&mut self, db_idx: usize, title: &str) {
        if let Some(db) = self.databases.get_mut(db_idx) {
            let row = DatabaseRow {
                id: Uuid::new_v4().to_string(),
                title: if title.trim().is_empty() {
                    "New item".into()
                } else {
                    title.trim().into()
                },
                values: BTreeMap::from([("status".into(), PropValue::Text("Planned".into()))]),
                parent_row_id: None,
                created_at: 1_766_700_000,
                updated_at: 1_766_700_000,
            };
            db.rows.push(row);
            self.toast = Some("Added row".into());
        }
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
            due_date: Some(self.journal_date.clone()),
            start_date: None,
            repeat: Recurrence::None,
            reminder_at: None,
            tags: Vec::new(),
            subtasks: Vec::new(),
            depends_on: Vec::new(),
        });
        self.new_task_text.clear();
        crate::platform::android::schedule_local_reminder(clean, 1_766_700_000);
        self.toast = Some("Task added".into());
    }

    pub fn review_first_card(&mut self, rating: ReviewRating) {
        if let Some(card) = self.flashcards.first_mut() {
            card.review(rating, 1_766_700_000);
            self.review_revealed = false;
            self.toast = Some("Scheduled next review".into());
        }
    }

    pub fn preview_assistant_share(&mut self) {
        if !self.prefs.assistant_enabled {
            self.toast = Some("Enable the optional AI assistant in Settings first.".into());
            return;
        }
        let shareable = self
            .pages
            .iter()
            .filter(|p| can_share_page_with_ai(p))
            .map(|p| p.display_title())
            .collect::<Vec<_>>()
            .join(", ");
        self.assistant.pending_consent_preview = Some(format!(
            "Prompt: {}\nExcluded: encrypted & locked pages.\nAvailable pages: {shareable}",
            self.assistant_draft.trim()
        ));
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
}

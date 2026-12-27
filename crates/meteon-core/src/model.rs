use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type PageId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PageKind {
    #[default]
    Page,
    Folder,
    Database,
    Canvas,
    Journal,
    Templates,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AppLanguage {
    #[default]
    En,
    Es,
    Pt,
    Ru,
}

impl AppLanguage {
    pub const ALL: &'static [AppLanguage] = &[
        AppLanguage::En,
        AppLanguage::Es,
        AppLanguage::Pt,
        AppLanguage::Ru,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AppLanguage::En => "English",
            AppLanguage::Es => "Español",
            AppLanguage::Pt => "Português",
            AppLanguage::Ru => "Русский",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReadingFont {
    #[default]
    Sans,
    Serif,
    Mono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DensityMode {
    Compact,
    #[default]
    Comfortable,
    Spacious,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HomeSection {
    Recent,
    Favorites,
    Journal,
    Tasks,
    Templates,
    Databases,
    Stats,
}

impl HomeSection {
    pub const ALL: &'static [HomeSection] = &[
        HomeSection::Recent,
        HomeSection::Favorites,
        HomeSection::Journal,
        HomeSection::Tasks,
        HomeSection::Templates,
        HomeSection::Databases,
        HomeSection::Stats,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HomeSection::Recent => "Recently visited",
            HomeSection::Favorites => "Favorites",
            HomeSection::Journal => "Today's journal",
            HomeSection::Tasks => "Open tasks",
            HomeSection::Templates => "Offline templates",
            HomeSection::Databases => "Databases",
            HomeSection::Stats => "Workspace summary",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalProfile {
    pub display_name: String,
    pub avatar: String,
    pub workspace_name: String,
    pub workspace_icon: String,
}

impl Default for LocalProfile {
    fn default() -> Self {
        Self {
            display_name: String::new(),
            avatar: String::new(),
            workspace_name: "Personal".to_string(),
            workspace_icon: String::new(),
        }
    }
}

impl LocalProfile {
    pub fn initial(&self) -> String {
        self.display_name
            .trim()
            .chars()
            .next()
            .or_else(|| self.workspace_name.trim().chars().next())
            .unwrap_or('M')
            .to_uppercase()
            .to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPreferences {
    pub profile: LocalProfile,
    pub theme: ThemeMode,
    pub accent_hex: String,
    pub font: ReadingFont,
    pub text_scale: f32,
    pub density: DensityMode,
    pub reduced_motion: bool,
    pub spellcheck: bool,
    pub autosave: bool,
    pub local_reminders: bool,
    pub app_lock_enabled: bool,
    pub hidden_home_sections: Vec<HomeSection>,
    pub assistant_enabled: bool,
    pub ai_consent_providers: BTreeMap<String, bool>,
    pub recent_searches: Vec<String>,
    #[serde(default)]
    pub language: AppLanguage,
    #[serde(default)]
    pub tag_colors: BTreeMap<String, String>,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            profile: LocalProfile::default(),
            theme: ThemeMode::System,
            accent_hex: "#529CCA".to_string(),
            font: ReadingFont::Sans,
            text_scale: 1.0,
            density: DensityMode::Comfortable,
            reduced_motion: false,
            spellcheck: true,
            autosave: true,
            local_reminders: true,
            app_lock_enabled: false,
            hidden_home_sections: Vec::new(),
            assistant_enabled: false,
            ai_consent_providers: BTreeMap::new(),
            recent_searches: Vec::new(),
            language: AppLanguage::En,
            tag_colors: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalCommentReply {
    pub id: String,
    pub author: String,
    pub body: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalComment {
    pub id: String,
    pub author: String,
    pub body: String,
    pub quote: Option<String>,
    pub created_at: i64,
    pub resolved: bool,
    #[serde(default)]
    pub block_id: Option<String>,
    #[serde(default)]
    pub replies: Vec<LocalCommentReply>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageSnapshot {
    pub id: String,
    pub saved_at: i64,
    pub title: String,
    pub markdown: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageMeta {
    pub id: PageId,
    pub parent_id: Option<PageId>,
    pub title: String,
    pub icon: Option<String>,
    pub cover: Option<String>,
    pub kind: PageKind,
    pub tags: Vec<String>,
    pub favorite: bool,
    pub locked: bool,
    pub encrypted: bool,
    pub archived_at: Option<i64>,
    pub trashed_at: Option<i64>,
    pub daily_date: Option<String>,
    pub order: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_opened_at: Option<i64>,
    pub extra_frontmatter: BTreeMap<String, serde_yaml_ng::Value>,
    pub file_path: Option<String>,
    pub comments: Vec<LocalComment>,
    #[serde(default)]
    pub small_text: bool,
    #[serde(default)]
    pub full_width: bool,
    #[serde(default)]
    pub font: Option<ReadingFont>,
}

impl PageMeta {
    pub fn display_title(&self) -> &str {
        if self.title.trim().is_empty() {
            "Untitled"
        } else {
            &self.title
        }
    }

    pub fn is_live(&self) -> bool {
        self.trashed_at.is_none() && self.archived_at.is_none()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NotificationItem {
    pub id: String,
    pub title: String,
    pub body: String,
    pub page_id: Option<PageId>,
    pub due_at: i64,
    pub read: bool,
    pub archived: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Route {
    Home,
    Page(PageId),
    Database(PageId),
    Canvas(PageId),
    Tasks,
    Calendar,
    Journal,
    Inbox,
    Templates,
    Search,
    Graph(Option<PageId>),
    Flashcards,
    Files,
    Tags,
    TagView(String),
    MindMap(PageId),
    QuickCapture,
    VaultManager,
    ImportExport,
    Archive,
    Trash,
    PdfNotes(String),
    Settings(SettingsTab),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SettingsTab {
    #[default]
    Index,
    Profile,
    Appearance,
    Editor,
    Language,
    Notifications,
    Privacy,
    Vault,
    Assistant,
    About,
}

impl SettingsTab {
    pub const ALL: &'static [SettingsTab] = &[
        SettingsTab::Profile,
        SettingsTab::Appearance,
        SettingsTab::Editor,
        SettingsTab::Language,
        SettingsTab::Notifications,
        SettingsTab::Privacy,
        SettingsTab::Vault,
        SettingsTab::Assistant,
        SettingsTab::About,
    ];

    pub fn title(self) -> &'static str {
        match self {
            SettingsTab::Index => "Settings",
            SettingsTab::Profile => "Profile",
            SettingsTab::Appearance => "Appearance",
            SettingsTab::Editor => "Editor",
            SettingsTab::Language => "Language",
            SettingsTab::Notifications => "Notifications",
            SettingsTab::Privacy => "Privacy & security",
            SettingsTab::Vault => "Vault & storage",
            SettingsTab::Assistant => "Assistant",
            SettingsTab::About => "About",
        }
    }
}

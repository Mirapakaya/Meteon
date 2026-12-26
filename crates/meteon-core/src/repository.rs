use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{
    assistant::AssistantState,
    canvas::CanvasDoc,
    database::DatabaseDef,
    editor::BlockDoc,
    flashcards::Flashcard,
    markdown::{parse_markdown_blocks, serialize_blocks_markdown, split_frontmatter},
    mindmap::MindMapDoc,
    model::{AppPreferences, NotificationItem, PageId, PageKind, PageMeta, PageSnapshot},
    storage::{atomic_write_bytes, save_page_markdown},
    tasks::TaskItem,
    templates::CustomTemplate,
};

const STATE_DIR: &str = ".meteon";
const STATE_FILE: &str = "workspace.json";

/// Complete persistent workspace snapshot stored atomically inside `<vault>/.meteon/`.
/// Markdown pages also live as plain `.md` files in the vault root for portability.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkspaceSnapshot {
    pub version: u32,
    pub prefs: AppPreferences,
    pub pages: Vec<PageMeta>,
    pub databases: Vec<DatabaseDef>,
    pub tasks: Vec<TaskItem>,
    pub notifications: Vec<NotificationItem>,
    pub canvas_doc: CanvasDoc,
    #[serde(default)]
    pub mindmaps: Vec<MindMapDoc>,
    pub flashcards: Vec<Flashcard>,
    #[serde(default)]
    pub custom_templates: Vec<CustomTemplate>,
    #[serde(default)]
    pub snapshots: BTreeMap<PageId, Vec<PageSnapshot>>,
    #[serde(default)]
    pub assistant: AssistantState,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VaultRegistry {
    pub active_vault: Option<PathBuf>,
    pub recent_vaults: Vec<PathBuf>,
}

fn state_path(vault_dir: &Path) -> PathBuf {
    vault_dir.join(STATE_DIR).join(STATE_FILE)
}

pub fn save_workspace(
    vault_dir: &Path,
    snapshot: &WorkspaceSnapshot,
    docs: &BTreeMap<PageId, BlockDoc>,
) -> std::io::Result<()> {
    fs::create_dir_all(vault_dir.join(STATE_DIR))?;
    let json = serde_json::to_vec_pretty(snapshot)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    atomic_write_bytes(&state_path(vault_dir), &json).map_err(std::io::Error::other)?;

    // Also persist live Markdown files cleanly for plain-file interoperability.
    for page in &snapshot.pages {
        if page.trashed_at.is_some() || page.encrypted {
            continue;
        }
        if let Some(doc) = docs.get(&page.id) {
            let md = serialize_blocks_markdown(doc);
            let _ = save_page_markdown(vault_dir, page, &md);
        }
    }

    // Persist JSON Canvas file as well.
    if !snapshot.canvas_doc.nodes.is_empty() || !snapshot.canvas_doc.edges.is_empty() {
        let canvas_json = serde_json::to_vec_pretty(&snapshot.canvas_doc)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        atomic_write_bytes(&vault_dir.join("Workspace.canvas"), &canvas_json)
            .map_err(std::io::Error::other)?;
    }

    Ok(())
}

/// Load a persisted vault without injecting fake sample data.
/// If no `workspace.json` exists, scans plain `.md` and `.canvas` files from disk.
pub fn load_workspace(vault_dir: &Path) -> (WorkspaceSnapshot, BTreeMap<PageId, BlockDoc>, bool) {
    let sp = state_path(vault_dir);
    if sp.is_file()
        && let Ok(bytes) = fs::read(&sp)
        && let Ok(mut snapshot) = serde_json::from_slice::<WorkspaceSnapshot>(&bytes)
    {
        let mut docs = BTreeMap::new();
        for page in &snapshot.pages {
            let rel = page
                .file_path
                .clone()
                .unwrap_or_else(|| format!("{}.md", page.display_title()));
            let path = vault_dir.join(&rel);
            if let Ok(raw) = fs::read_to_string(&path) {
                let parsed = split_frontmatter(&raw);
                docs.insert(page.id.clone(), parse_markdown_blocks(&parsed.body));
            } else {
                docs.insert(page.id.clone(), BlockDoc::with_empty_paragraph());
            }
        }
        if snapshot.canvas_doc.nodes.is_empty() {
            let cp = vault_dir.join("Workspace.canvas");
            if let Ok(raw) = fs::read_to_string(cp)
                && let Ok(cd) = serde_json::from_str::<CanvasDoc>(&raw)
            {
                snapshot.canvas_doc = cd;
            }
        }
        return (snapshot, docs, true);
    }

    // Fallback: scan existing plain Markdown vault directly.
    let mut pages = Vec::new();
    let mut docs = BTreeMap::new();
    scan_markdown_dir(vault_dir, vault_dir, &mut pages, &mut docs);

    let mut canvas_doc = CanvasDoc::default();
    if let Ok(raw) = fs::read_to_string(vault_dir.join("Workspace.canvas"))
        && let Ok(cd) = serde_json::from_str::<CanvasDoc>(&raw)
    {
        canvas_doc = cd;
    }

    let existed = !pages.is_empty() || !canvas_doc.nodes.is_empty();
    let snap = WorkspaceSnapshot {
        version: 1,
        prefs: crate::storage::load_preferences(vault_dir),
        pages,
        canvas_doc,
        ..Default::default()
    };
    (snap, docs, existed)
}

fn scan_markdown_dir(
    root: &Path,
    dir: &Path,
    pages: &mut Vec<PageMeta>,
    docs: &mut BTreeMap<PageId, BlockDoc>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut sorted: Vec<_> = entries.flatten().collect();
    sorted.sort_by_key(|e| e.file_name());
    let now = crate::clock::now_unix();
    for entry in sorted {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            scan_markdown_dir(root, &path, pages, docs);
            continue;
        }
        if !name.ends_with(".md") {
            continue;
        }
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let parsed = split_frontmatter(&raw);
        let title = parsed
            .frontmatter
            .get("title")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| name.trim_end_matches(".md").to_string());
        let icon = parsed
            .frontmatter
            .get("icon")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        let tags = parsed
            .frontmatter
            .get("tags")
            .and_then(|v| v.as_sequence())
            .map(|seq| {
                seq.iter()
                    .filter_map(|t| t.as_str().map(str::to_string))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let id = format!("scan-{}", pages.len() + 1);
        let meta = PageMeta {
            id: id.clone(),
            parent_id: None,
            title,
            icon,
            cover: None,
            kind: PageKind::Page,
            tags,
            favorite: false,
            locked: false,
            encrypted: false,
            archived_at: None,
            trashed_at: None,
            daily_date: None,
            order: pages.len() as i64,
            created_at: now,
            updated_at: now,
            last_opened_at: None,
            extra_frontmatter: parsed.frontmatter,
            file_path: Some(rel.to_string_lossy().replace('\\', "/")),
            comments: Vec::new(),
        };
        docs.insert(id, parse_markdown_blocks(&parsed.body));
        pages.push(meta);
    }
}

pub fn load_registry(config_dir: &Path) -> VaultRegistry {
    let p = config_dir.join("vaults.json");
    fs::read(&p)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save_registry(config_dir: &Path, reg: &VaultRegistry) -> std::io::Result<()> {
    fs::create_dir_all(config_dir)?;
    let bytes = serde_json::to_vec_pretty(reg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    atomic_write_bytes(&config_dir.join("vaults.json"), &bytes).map_err(std::io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        canvas::CanvasNode,
        database::sample_travel_database,
        editor::{Block, BlockKind},
        flashcards::Flashcard,
        tasks::{Priority, Recurrence},
    };

    #[test]
    fn full_workspace_save_close_reopen_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let now = crate::clock::now_unix();
        let page = PageMeta {
            id: "p1".into(),
            parent_id: None,
            title: "Project Plan".into(),
            icon: Some("✦".into()),
            cover: None,
            kind: PageKind::Page,
            tags: vec!["work".into()],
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
            file_path: Some("Project Plan.md".into()),
            comments: vec![],
        };
        let mut docs = BTreeMap::new();
        docs.insert(
            "p1".into(),
            BlockDoc {
                blocks: vec![Block::new(
                    BlockKind::Paragraph,
                    "Persisted across restarts.",
                )],
            },
        );
        let snap = WorkspaceSnapshot {
            version: 1,
            prefs: AppPreferences::default(),
            pages: vec![page],
            databases: vec![sample_travel_database(now)],
            tasks: vec![TaskItem {
                id: "t1".into(),
                page_id: Some("p1".into()),
                title: "Ship tests".into(),
                notes: "All green".into(),
                done: false,
                priority: Priority::High,
                due_date: Some("2026-12-30".into()),
                start_date: None,
                repeat: Recurrence::Weekly,
                reminder_at: None,
                tags: vec!["dev".into()],
                subtasks: vec![("Core".into(), true)],
                depends_on: vec![],
            }],
            notifications: vec![NotificationItem {
                id: "n1".into(),
                title: "Reminder".into(),
                body: "Check tasks".into(),
                page_id: Some("p1".into()),
                due_at: now,
                read: false,
                archived: false,
            }],
            canvas_doc: CanvasDoc {
                nodes: vec![CanvasNode {
                    id: "cn1".into(),
                    kind: "text".into(),
                    text: "Idea".into(),
                    x: 100.0,
                    y: 120.0,
                    width: 200.0,
                    height: 80.0,
                    color: Some("#529CCA".into()),
                }],
                edges: vec![],
                ..Default::default()
            },
            mindmaps: vec![MindMapDoc::new("mm1".into(), "Root".into())],
            flashcards: vec![Flashcard {
                id: "fc1".into(),
                deck: "Rust".into(),
                question: "Borrow?".into(),
                answer: "Reference without ownership".into(),
                interval_days: 1,
                ease: 2.5,
                reps: 0,
                due_at: now,
            }],
            ..Default::default()
        };

        save_workspace(dir.path(), &snap, &docs).unwrap();
        let (loaded, loaded_docs, existed) = load_workspace(dir.path());
        assert!(existed);
        assert_eq!(loaded.pages.len(), 1);
        assert_eq!(loaded.pages[0].title, "Project Plan");
        assert_eq!(
            loaded_docs["p1"].blocks[0].text,
            "Persisted across restarts."
        );
        assert_eq!(loaded.databases.len(), 1);
        assert_eq!(loaded.tasks.len(), 1);
        assert_eq!(loaded.notifications.len(), 1);
        assert_eq!(loaded.canvas_doc.nodes.len(), 1);
        assert_eq!(loaded.mindmaps.len(), 1);
        assert_eq!(loaded.flashcards.len(), 1);
    }

    #[test]
    fn scans_existing_plain_markdown_vault_without_workspace_json() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("Alpha.md"),
            "---\ntitle: Alpha\ncustom: preserved\n---\nHello world\n",
        )
        .unwrap();
        let (loaded, docs, existed) = load_workspace(dir.path());
        assert!(existed);
        assert_eq!(loaded.pages.len(), 1);
        assert_eq!(loaded.pages[0].title, "Alpha");
        assert!(loaded.pages[0].extra_frontmatter.contains_key("custom"));
        assert!(!docs[&loaded.pages[0].id].blocks.is_empty());
    }
}

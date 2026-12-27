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
    storage::{atomic_write_bytes, save_page_markdown, validate_relative_path},
    tasks::TaskItem,
    templates::CustomTemplate,
};

const STATE_DIR: &str = ".meteon";
const STATE_FILE: &str = "workspace.json";
const JOURNAL_FILE: &str = "journal.json";
const BLOCKS_DIR: &str = "blocks";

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
    #[serde(default)]
    pub expanded_tree_ids: Vec<String>,
    #[serde(default)]
    pub onboarding_complete: bool,
    #[serde(default)]
    pub local_chats: Vec<String>,
    #[serde(default)]
    pub assistant_persona_name: String,
    #[serde(default)]
    pub attachments: Vec<crate::assets::AttachmentMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VaultRegistry {
    pub active_vault: Option<PathBuf>,
    pub recent_vaults: Vec<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct WriteJournal {
    started_at: i64,
    dirty_pages: Vec<PageId>,
    deleted_files: Vec<String>,
    write_meta: bool,
}

#[derive(Debug, Clone)]
pub struct LoadWorkspaceOutcome {
    pub snapshot: WorkspaceSnapshot,
    pub docs: BTreeMap<PageId, BlockDoc>,
    pub existed: bool,
    pub warning: Option<String>,
    pub corrupt_backup: Option<PathBuf>,
    pub read_only_corrupt: bool,
    pub recovered_journal: bool,
}

fn state_path(vault_dir: &Path) -> PathBuf {
    vault_dir.join(STATE_DIR).join(STATE_FILE)
}

fn journal_path(vault_dir: &Path) -> PathBuf {
    vault_dir.join(STATE_DIR).join(JOURNAL_FILE)
}

fn block_doc_path(vault_dir: &Path, page_id: &str) -> PathBuf {
    vault_dir
        .join(STATE_DIR)
        .join(BLOCKS_DIR)
        .join(format!("{page_id}.json"))
}

fn ensure_not_corrupt_on_disk(vault_dir: &Path) -> std::io::Result<()> {
    let sp = state_path(vault_dir);
    if sp.is_file() {
        let bytes = fs::read(&sp)?;
        if serde_json::from_slice::<WorkspaceSnapshot>(&bytes).is_err() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Refusing to overwrite corrupt workspace.json; backup preserved.",
            ));
        }
    }
    Ok(())
}

fn write_single_page(vault_dir: &Path, page: &PageMeta, doc: &BlockDoc) -> std::io::Result<()> {
    // 1. Lossless block doc metadata in .meteon/blocks/<id>.json
    let bp = block_doc_path(vault_dir, &page.id);
    let doc_bytes = serde_json::to_vec(doc)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    atomic_write_bytes(&bp, &doc_bytes).map_err(std::io::Error::other)?;

    // 2. Readable plain Markdown file for portability (skip trashed/encrypted)
    if page.trashed_at.is_none() && !page.encrypted {
        let md = serialize_blocks_markdown(doc);
        save_page_markdown(vault_dir, page, &md).map_err(std::io::Error::other)?;
    }
    Ok(())
}

/// Incremental save with crash-recovery journal: writes only changed pages and metadata.
pub fn save_dirty_workspace(
    vault_dir: &Path,
    snapshot: &WorkspaceSnapshot,
    docs: &BTreeMap<PageId, BlockDoc>,
    dirty_pages: &[PageId],
    deleted_files: &[String],
    write_meta: bool,
) -> std::io::Result<()> {
    fs::create_dir_all(vault_dir.join(STATE_DIR))?;
    if write_meta {
        ensure_not_corrupt_on_disk(vault_dir)?;
    }

    let journal = WriteJournal {
        started_at: crate::clock::now_unix(),
        dirty_pages: dirty_pages.to_vec(),
        deleted_files: deleted_files.to_vec(),
        write_meta,
    };
    let jbytes = serde_json::to_vec(&journal)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    atomic_write_bytes(&journal_path(vault_dir), &jbytes).map_err(std::io::Error::other)?;

    for pid in dirty_pages {
        if let Some(page) = snapshot.pages.iter().find(|p| &p.id == pid)
            && let Some(doc) = docs.get(pid)
        {
            write_single_page(vault_dir, page, doc)?;
        }
    }

    for rel in deleted_files {
        if let Ok(safe) = validate_relative_path(rel) {
            let full = vault_dir.join(safe);
            if full.is_file() {
                fs::remove_file(&full)?;
            }
        }
    }

    if write_meta {
        let json = serde_json::to_vec_pretty(snapshot)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        atomic_write_bytes(&state_path(vault_dir), &json).map_err(std::io::Error::other)?;
        if !snapshot.canvas_doc.nodes.is_empty() || !snapshot.canvas_doc.edges.is_empty() {
            let canvas_json = serde_json::to_vec_pretty(&snapshot.canvas_doc)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            atomic_write_bytes(&vault_dir.join("Workspace.canvas"), &canvas_json)
                .map_err(std::io::Error::other)?;
        }
    }

    let jp = journal_path(vault_dir);
    if jp.exists() {
        let _ = fs::remove_file(&jp);
    }
    Ok(())
}

/// Full atomic save (used for initial creation, migration, tests, and full flushes).
pub fn save_workspace(
    vault_dir: &Path,
    snapshot: &WorkspaceSnapshot,
    docs: &BTreeMap<PageId, BlockDoc>,
) -> std::io::Result<()> {
    let all_pages: Vec<PageId> = snapshot.pages.iter().map(|p| p.id.clone()).collect();
    save_dirty_workspace(vault_dir, snapshot, docs, &all_pages, &[], true)
}

/// Load a vault with full corrupt-file protection, backup, and crash-journal detection.
pub fn load_workspace_checked(vault_dir: &Path) -> LoadWorkspaceOutcome {
    let jp = journal_path(vault_dir);
    let recovered_journal = jp.is_file();
    if recovered_journal {
        let _ = fs::remove_file(&jp);
    }

    let sp = state_path(vault_dir);
    if sp.is_file() {
        match fs::read(&sp) {
            Ok(bytes) => match serde_json::from_slice::<WorkspaceSnapshot>(&bytes) {
                Ok(mut snapshot) => {
                    let mut docs = BTreeMap::new();
                    for page in &snapshot.pages {
                        let bp = block_doc_path(vault_dir, &page.id);
                        if bp.is_file()
                            && let Ok(bb) = fs::read(&bp)
                            && let Ok(bd) = serde_json::from_slice::<BlockDoc>(&bb)
                        {
                            docs.insert(page.id.clone(), bd);
                            continue;
                        }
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
                    if snapshot.version < 2 {
                        snapshot.version = 2;
                    }
                    let warning = if recovered_journal {
                        Some("Recovered safely from an interrupted save.".to_string())
                    } else {
                        None
                    };
                    return LoadWorkspaceOutcome {
                        snapshot,
                        docs,
                        existed: true,
                        warning,
                        corrupt_backup: None,
                        read_only_corrupt: false,
                        recovered_journal,
                    };
                }
                Err(e) => {
                    let backup_name =
                        format!("workspace.json.corrupt.{}.bak", crate::clock::now_unix());
                    let backup_path = vault_dir.join(STATE_DIR).join(backup_name);
                    let _ = fs::copy(&sp, &backup_path);
                    let mut pages = Vec::new();
                    let mut docs = BTreeMap::new();
                    scan_markdown_dir(vault_dir, vault_dir, &mut pages, &mut docs);
                    let snap = WorkspaceSnapshot {
                        version: 2,
                        prefs: crate::storage::load_preferences(vault_dir),
                        pages,
                        ..Default::default()
                    };
                    return LoadWorkspaceOutcome {
                        snapshot: snap,
                        docs,
                        existed: true,
                        warning: Some(format!(
                            "workspace.json could not be read ({e}). A backup was saved to .meteon/{}. Saving is paused so tasks and databases are never overwritten.",
                            backup_path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("backup")
                        )),
                        corrupt_backup: Some(backup_path),
                        read_only_corrupt: true,
                        recovered_journal,
                    };
                }
            },
            Err(e) => {
                return LoadWorkspaceOutcome {
                    snapshot: WorkspaceSnapshot {
                        version: 2,
                        ..Default::default()
                    },
                    docs: BTreeMap::new(),
                    existed: true,
                    warning: Some(format!(
                        "Could not read workspace.json ({e}). Saving is paused to protect existing data."
                    )),
                    corrupt_backup: None,
                    read_only_corrupt: true,
                    recovered_journal,
                };
            }
        }
    }

    // No workspace.json yet: scan plain .md / .canvas files if present.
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
        version: 2,
        prefs: crate::storage::load_preferences(vault_dir),
        pages,
        canvas_doc,
        ..Default::default()
    };
    LoadWorkspaceOutcome {
        snapshot: snap,
        docs,
        existed,
        warning: None,
        corrupt_backup: None,
        read_only_corrupt: false,
        recovered_journal,
    }
}

/// Backward-compatible wrapper returning `(snapshot, docs, existed)`.
pub fn load_workspace(vault_dir: &Path) -> (WorkspaceSnapshot, BTreeMap<PageId, BlockDoc>, bool) {
    let out = load_workspace_checked(vault_dir);
    (out.snapshot, out.docs, out.existed)
}

fn stable_scan_id(rel_path: &str) -> String {
    // Deterministic 64-bit FNV-1a hash so adding/renaming unrelated files never shifts IDs.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in rel_path.bytes() {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("scan-{hash:016x}")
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
        let rel_str = rel.to_string_lossy().replace('\\', "/");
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
        let id = parsed
            .frontmatter
            .get("meteon_id")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| stable_scan_id(&rel_str));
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
            file_path: Some(rel_str),
            comments: Vec::new(),
            small_text: false,
            full_width: false,
            font: None,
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
            icon: Some("📋".into()),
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
            comments: Vec::new(),
            small_text: false,
            full_width: false,
            font: None,
        };
        let mut doc = BlockDoc::with_empty_paragraph();
        doc.blocks.push(Block::new(BlockKind::Heading1, "Roadmap"));
        let docs = BTreeMap::from([("p1".into(), doc)]);
        let mut canvas = CanvasDoc::default();
        canvas.add_node("card", "Card", 10.0, 20.0);
        let snap = WorkspaceSnapshot {
            version: 2,
            prefs: AppPreferences::default(),
            pages: vec![page],
            databases: vec![sample_travel_database(now)],
            tasks: vec![crate::tasks::TaskItem {
                id: "t1".into(),
                page_id: Some("p1".into()),
                title: "Ship".into(),
                notes: String::new(),
                done: false,
                priority: Priority::High,
                due_date: Some("2026-12-31".into()),
                start_date: None,
                repeat: Recurrence::None,
                reminder_at: None,
                tags: Vec::new(),
                subtasks: Vec::new(),
                depends_on: Vec::new(),
            }],
            notifications: Vec::new(),
            canvas_doc: canvas,
            mindmaps: Vec::new(),
            flashcards: vec![Flashcard {
                id: "f1".into(),
                deck: "General".into(),
                question: "Q".into(),
                answer: "A".into(),
                ease: 2.5,
                interval_days: 1,
                reps: 0,
                due_at: now,
            }],
            custom_templates: Vec::new(),
            snapshots: BTreeMap::new(),
            assistant: AssistantState::default(),
            expanded_tree_ids: Vec::new(),
            onboarding_complete: true,
            local_chats: Vec::new(),
            assistant_persona_name: String::new(),
            attachments: Vec::new(),
        };
        save_workspace(dir.path(), &snap, &docs).unwrap();
        let (loaded, loaded_docs, existed) = load_workspace(dir.path());
        assert!(existed);
        assert_eq!(loaded.pages.len(), 1);
        assert_eq!(loaded.databases.len(), 1);
        assert_eq!(loaded.tasks.len(), 1);
        assert_eq!(loaded.flashcards.len(), 1);
        assert_eq!(loaded_docs["p1"].blocks.len(), 2);
    }

    #[test]
    fn scans_existing_plain_markdown_vault_without_workspace_json() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("Note.md"),
            "---\ntitle: Existing Note\n---\n# Hello\nBody text",
        )
        .unwrap();
        let (snap, docs, existed) = load_workspace(dir.path());
        assert!(existed);
        assert_eq!(snap.pages.len(), 1);
        assert_eq!(snap.pages[0].title, "Existing Note");
        assert_eq!(docs[&snap.pages[0].id].blocks.len(), 2);
    }
}

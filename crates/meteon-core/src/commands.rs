//! Validated, undo-aware workspace & editor command helpers (Phase 1 core rules).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::Path;

use uuid::Uuid;

use crate::{
    database::{DatabaseDef, DatabaseRow, DatabaseViewKind, PropValue},
    editor::{Block, BlockDoc, BlockKind},
    model::{PageId, PageMeta, PageSnapshot},
    storage::{safe_filename, validate_relative_path},
};

pub const TYPING_COALESCE_MS: u64 = 800;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandError(pub String);

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CommandError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub title: String,
    pub doc: BlockDoc,
}

/// Per-page undo/redo stack covering typing (grouped by pause), title edits, toggles,
/// splits, merges, deletes, moves, turn-into, and duplicate operations.
#[derive(Debug, Clone, Default)]
pub struct PageHistory {
    undo_stack: Vec<HistoryEntry>,
    redo_stack: Vec<HistoryEntry>,
    max_entries: usize,
    last_typing_ms: Option<u64>,
    last_was_typing: bool,
}

impl PageHistory {
    pub fn new(max_entries: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_entries: max_entries.max(8),
            last_typing_ms: None,
            last_was_typing: false,
        }
    }

    /// Record the state *before* applying an edit.
    /// Consecutive typing events within `TYPING_COALESCE_MS` coalesce into a single undo step.
    pub fn record_edit(
        &mut self,
        before_title: String,
        before_doc: BlockDoc,
        now_ms: u64,
        coalesce_typing: bool,
    ) {
        let should_coalesce = coalesce_typing
            && self.last_was_typing
            && self
                .last_typing_ms
                .is_some_and(|prev| now_ms.saturating_sub(prev) <= TYPING_COALESCE_MS);
        self.last_typing_ms = if coalesce_typing { Some(now_ms) } else { None };
        self.last_was_typing = coalesce_typing;
        if should_coalesce {
            return;
        }
        let entry = HistoryEntry {
            title: before_title,
            doc: before_doc,
        };
        if self.undo_stack.last() == Some(&entry) {
            self.redo_stack.clear();
            return;
        }
        self.undo_stack.push(entry);
        if self.undo_stack.len() > self.max_entries {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current: HistoryEntry) -> Option<HistoryEntry> {
        let prev = self.undo_stack.pop()?;
        self.last_was_typing = false;
        self.last_typing_ms = None;
        self.redo_stack.push(current);
        Some(prev)
    }

    pub fn redo(&mut self, current: HistoryEntry) -> Option<HistoryEntry> {
        let next = self.redo_stack.pop()?;
        self.last_was_typing = false;
        self.last_typing_ms = None;
        self.undo_stack.push(current);
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockEditOutcome {
    pub focus_block_id: String,
    pub changed_block_ids: Vec<String>,
}

fn floor_char_boundary(s: &str, idx: usize) -> usize {
    let mut i = idx.min(s.len());
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Split a block on Enter.
/// - List items continue with the same kind (Todo unchecked).
/// - Empty list/todo/toggle items outdent first, then flatten to Paragraph.
/// - Headings/quotes/callouts split into a new Paragraph below.
pub fn split_block_at(
    doc: &mut BlockDoc,
    block_id: &str,
    split_byte: usize,
) -> Result<BlockEditOutcome, CommandError> {
    let idx = doc
        .blocks
        .iter()
        .position(|b| b.id == block_id)
        .ok_or_else(|| CommandError("Block not found.".into()))?;
    let cur = doc.blocks[idx].clone();
    let is_list_like = matches!(
        cur.kind,
        BlockKind::BulletList | BlockKind::NumberedList | BlockKind::Todo | BlockKind::Toggle
    );
    if is_list_like && cur.text.trim().is_empty() {
        if cur.indent > 0 {
            doc.blocks[idx].indent -= 1;
        } else {
            doc.blocks[idx].kind = BlockKind::Paragraph;
        }
        return Ok(BlockEditOutcome {
            focus_block_id: cur.id.clone(),
            changed_block_ids: vec![cur.id],
        });
    }
    let pos = floor_char_boundary(&cur.text, split_byte);
    let left = cur.text[..pos].to_string();
    let right = cur.text[pos..].to_string();
    doc.blocks[idx].text = left;

    let next_kind = if is_list_like {
        cur.kind
    } else {
        BlockKind::Paragraph
    };
    let mut next_block = Block::new(next_kind, right);
    next_block.indent = if is_list_like { cur.indent } else { 0 };
    let new_id = next_block.id.clone();
    doc.blocks.insert(idx + 1, next_block);
    Ok(BlockEditOutcome {
        focus_block_id: new_id.clone(),
        changed_block_ids: vec![cur.id, new_id],
    })
}

/// Handle Backspace at the start of a block.
/// - Styled blocks (H1-H3, lists, todo, toggle, quote, callout, code, equation) flatten to Paragraph first.
/// - Paragraphs at index > 0 merge into the previous block and remove the current block.
pub fn backspace_at_start(
    doc: &mut BlockDoc,
    block_id: &str,
) -> Result<BlockEditOutcome, CommandError> {
    let idx = doc
        .blocks
        .iter()
        .position(|b| b.id == block_id)
        .ok_or_else(|| CommandError("Block not found.".into()))?;
    if doc.blocks[idx].kind != BlockKind::Paragraph {
        doc.blocks[idx].kind = BlockKind::Paragraph;
        doc.blocks[idx].checked = false;
        return Ok(BlockEditOutcome {
            focus_block_id: block_id.to_string(),
            changed_block_ids: vec![block_id.to_string()],
        });
    }
    if idx == 0 {
        return Ok(BlockEditOutcome {
            focus_block_id: block_id.to_string(),
            changed_block_ids: Vec::new(),
        });
    }
    let cur = doc.blocks.remove(idx);
    let prev_id = doc.blocks[idx - 1].id.clone();
    if doc.blocks[idx - 1].kind == BlockKind::Divider {
        // Keep divider untouched and remove empty paragraph cleanly if empty, else leave intact
        if !cur.text.is_empty() {
            doc.blocks.insert(idx, cur);
            return Ok(BlockEditOutcome {
                focus_block_id: block_id.to_string(),
                changed_block_ids: Vec::new(),
            });
        }
        return Ok(BlockEditOutcome {
            focus_block_id: prev_id.clone(),
            changed_block_ids: vec![prev_id],
        });
    }
    doc.blocks[idx - 1].text.push_str(&cur.text);
    Ok(BlockEditOutcome {
        focus_block_id: prev_id.clone(),
        changed_block_ids: vec![prev_id],
    })
}

/// Handle Delete at the end of a block: merges the next block into the current block.
pub fn delete_at_end(doc: &mut BlockDoc, block_id: &str) -> Result<BlockEditOutcome, CommandError> {
    let idx = doc
        .blocks
        .iter()
        .position(|b| b.id == block_id)
        .ok_or_else(|| CommandError("Block not found.".into()))?;
    if idx + 1 >= doc.blocks.len() {
        return Ok(BlockEditOutcome {
            focus_block_id: block_id.to_string(),
            changed_block_ids: Vec::new(),
        });
    }
    let next = doc.blocks.remove(idx + 1);
    doc.blocks[idx].text.push_str(&next.text);
    Ok(BlockEditOutcome {
        focus_block_id: block_id.to_string(),
        changed_block_ids: vec![block_id.to_string()],
    })
}

/// Delete a block by stable ID, always keeping at least one empty paragraph.
pub fn delete_block(doc: &mut BlockDoc, block_id: &str) -> Result<BlockEditOutcome, CommandError> {
    let idx = doc
        .blocks
        .iter()
        .position(|b| b.id == block_id)
        .ok_or_else(|| CommandError("Block not found.".into()))?;
    doc.blocks.remove(idx);
    if doc.blocks.is_empty() {
        let p = Block::new(BlockKind::Paragraph, "");
        let new_id = p.id.clone();
        doc.blocks.push(p);
        return Ok(BlockEditOutcome {
            focus_block_id: new_id.clone(),
            changed_block_ids: vec![new_id],
        });
    }
    let focus_idx = idx.saturating_sub(1).min(doc.blocks.len() - 1);
    let fid = doc.blocks[focus_idx].id.clone();
    Ok(BlockEditOutcome {
        focus_block_id: fid.clone(),
        changed_block_ids: vec![fid],
    })
}

/// Compute contiguous 1-based ordinals for `BlockKind::NumberedList` runs per indent level.
pub fn numbered_list_ordinals(doc: &BlockDoc) -> Vec<Option<usize>> {
    let mut out = Vec::with_capacity(doc.blocks.len());
    let mut counters: [usize; 7] = [0; 7];
    for b in &doc.blocks {
        if b.kind == BlockKind::NumberedList {
            let level = (b.indent as usize).min(6);
            counters[level] += 1;
            for c in counters.iter_mut().skip(level + 1) {
                *c = 0;
            }
            out.push(Some(counters[level]));
        } else {
            counters = [0; 7];
            out.push(None);
        }
    }
    out
}

/// Guard every mutating page/block path against missing, locked, or trashed pages.
pub fn ensure_page_editable(pages: &[PageMeta], page_id: &str) -> Result<(), CommandError> {
    let page = pages
        .iter()
        .find(|p| p.id == page_id)
        .ok_or_else(|| CommandError("Page not found.".into()))?;
    if page.trashed_at.is_some() {
        return Err(CommandError(
            "This page is in Trash. Restore it to edit.".into(),
        ));
    }
    if page.locked {
        return Err(CommandError(
            "This page is locked. Unlock it to make changes.".into(),
        ));
    }
    Ok(())
}

pub fn rename_page(
    pages: &mut [PageMeta],
    page_id: &str,
    new_title: &str,
    now: i64,
) -> Result<(), CommandError> {
    ensure_page_editable(pages, page_id)?;
    let page = pages
        .iter_mut()
        .find(|p| p.id == page_id)
        .ok_or_else(|| CommandError("Page not found.".into()))?;
    page.title = new_title.to_string();
    page.updated_at = now;
    Ok(())
}

pub fn set_page_locked(
    pages: &mut [PageMeta],
    page_id: &str,
    locked: bool,
    now: i64,
) -> Result<(), CommandError> {
    let page = pages
        .iter_mut()
        .find(|p| p.id == page_id)
        .ok_or_else(|| CommandError("Page not found.".into()))?;
    if page.trashed_at.is_some() {
        return Err(CommandError("Cannot change lock on a trashed page.".into()));
    }
    page.locked = locked;
    page.updated_at = now;
    Ok(())
}

/// Cycle-safe BFS returning `root_id` plus all descendant page IDs.
pub fn page_subtree_ids(pages: &[PageMeta], root_id: &str) -> Vec<PageId> {
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    let mut order = Vec::new();
    if pages.iter().any(|p| p.id == root_id) {
        visited.insert(root_id.to_string());
        queue.push_back(root_id.to_string());
    }
    while let Some(cur) = queue.pop_front() {
        order.push(cur.clone());
        for p in pages {
            if p.parent_id.as_deref() == Some(cur.as_str()) && visited.insert(p.id.clone()) {
                queue.push_back(p.id.clone());
            }
        }
    }
    order
}

pub fn can_move_page(
    pages: &[PageMeta],
    page_id: &str,
    new_parent_id: Option<&str>,
) -> Result<(), CommandError> {
    ensure_page_editable(pages, page_id)?;
    let Some(target) = new_parent_id else {
        return Ok(());
    };
    if target == page_id {
        return Err(CommandError("A page cannot be moved into itself.".into()));
    }
    let target_meta = pages
        .iter()
        .find(|p| p.id == target)
        .ok_or_else(|| CommandError("Destination page not found.".into()))?;
    if target_meta.trashed_at.is_some() {
        return Err(CommandError("Cannot move a page into Trash.".into()));
    }
    let subtree = page_subtree_ids(pages, page_id);
    if subtree.iter().any(|id| id == target) {
        return Err(CommandError(
            "A page cannot be moved inside one of its own sub-pages.".into(),
        ));
    }
    Ok(())
}

pub fn valid_move_targets<'a>(
    pages: &'a [PageMeta],
    moving_page_id: &str,
    query: &str,
) -> Vec<&'a PageMeta> {
    let blocked: BTreeSet<String> = page_subtree_ids(pages, moving_page_id)
        .into_iter()
        .collect();
    let q = query.trim().to_lowercase();
    pages
        .iter()
        .filter(|p| {
            p.is_live()
                && !blocked.contains(&p.id)
                && (q.is_empty() || p.display_title().to_lowercase().contains(&q))
        })
        .collect()
}

pub fn move_page(
    pages: &mut [PageMeta],
    page_id: &str,
    new_parent_id: Option<&str>,
) -> Result<(), CommandError> {
    can_move_page(pages, page_id, new_parent_id)?;
    let page = pages
        .iter_mut()
        .find(|p| p.id == page_id)
        .ok_or_else(|| CommandError("Page not found.".into()))?;
    page.parent_id = new_parent_id.map(str::to_string);
    Ok(())
}

/// Deep-duplicate a page with fresh stable IDs preserving parent, cover, icon, tags,
/// extra frontmatter, kind, blocks, and any linked inline database definition & rows.
pub fn duplicate_page(
    pages: &mut Vec<PageMeta>,
    docs: &mut BTreeMap<PageId, BlockDoc>,
    databases: &mut Vec<DatabaseDef>,
    page_id: &str,
    now: i64,
) -> Result<PageId, CommandError> {
    let orig = pages
        .iter()
        .find(|p| p.id == page_id)
        .cloned()
        .ok_or_else(|| CommandError("Page not found.".into()))?;
    let new_id = format!("p-{}", Uuid::new_v4());
    let new_title = format!("{} (copy)", orig.display_title());
    let file_path = unique_page_filename(pages, &new_id, &new_title);
    let copy_meta = PageMeta {
        id: new_id.clone(),
        parent_id: orig.parent_id.clone(),
        title: new_title,
        icon: orig.icon.clone(),
        cover: orig.cover.clone(),
        kind: orig.kind,
        tags: orig.tags.clone(),
        favorite: false,
        locked: false,
        encrypted: orig.encrypted,
        archived_at: None,
        trashed_at: None,
        daily_date: None,
        order: pages.len() as i64,
        created_at: now,
        updated_at: now,
        last_opened_at: Some(now),
        extra_frontmatter: orig.extra_frontmatter.clone(),
        file_path: Some(file_path),
        comments: Vec::new(),
        small_text: orig.small_text,
        full_width: orig.full_width,
        font: orig.font,
    };
    let mut new_doc = docs
        .get(page_id)
        .cloned()
        .unwrap_or_else(BlockDoc::with_empty_paragraph);
    for blk in &mut new_doc.blocks {
        blk.id = Uuid::new_v4().to_string();
    }
    pages.push(copy_meta);
    docs.insert(new_id.clone(), new_doc);

    if let Some(orig_db) = databases.iter().find(|d| d.id == page_id).cloned() {
        let mut db_copy = orig_db;
        db_copy.id = new_id.clone();
        db_copy.name = format!("{} (copy)", db_copy.name);
        for prop in &mut db_copy.properties {
            for opt in &mut prop.options {
                opt.id = Uuid::new_v4().to_string();
            }
        }
        for row in &mut db_copy.rows {
            row.id = Uuid::new_v4().to_string();
            row.created_at = now;
            row.updated_at = now;
        }
        databases.push(db_copy);
    }
    Ok(new_id)
}

/// Move a page and its entire descendant subtree to Trash.
pub fn trash_page_subtree(
    pages: &mut [PageMeta],
    page_id: &str,
    now: i64,
) -> Result<Vec<PageId>, CommandError> {
    let page = pages
        .iter()
        .find(|p| p.id == page_id)
        .ok_or_else(|| CommandError("Page not found.".into()))?;
    if page.locked {
        return Err(CommandError(
            "Unlock this page before moving it to Trash.".into(),
        ));
    }
    let ids = page_subtree_ids(pages, page_id);
    for p in pages.iter_mut() {
        if ids.contains(&p.id) && p.trashed_at.is_none() {
            p.trashed_at = Some(now);
            p.updated_at = now;
        }
    }
    Ok(ids)
}

/// Restore a trashed page and its subtree; promotes root to top-level if parent is missing/trashed.
pub fn restore_page_subtree(
    pages: &mut [PageMeta],
    page_id: &str,
) -> Result<Vec<PageId>, CommandError> {
    let parent_id = pages
        .iter()
        .find(|p| p.id == page_id)
        .ok_or_else(|| CommandError("Page not found.".into()))?
        .parent_id
        .clone();
    let parent_alive = parent_id
        .as_deref()
        .is_some_and(|pid| pages.iter().any(|p| p.id == pid && p.trashed_at.is_none()));
    let ids = page_subtree_ids(pages, page_id);
    for p in pages.iter_mut() {
        if ids.contains(&p.id) {
            p.trashed_at = None;
        }
        if p.id == page_id && !parent_alive {
            p.parent_id = None;
        }
    }
    Ok(ids)
}

/// Permanently remove a page subtree from memory and delete its Markdown & block metadata files,
/// then prune unreferenced files in `assets/` / `attachments/`.
pub fn delete_page_forever(
    vault_dir: &Path,
    pages: &mut Vec<PageMeta>,
    docs: &mut BTreeMap<PageId, BlockDoc>,
    snapshots: &mut BTreeMap<PageId, Vec<PageSnapshot>>,
    databases: &mut Vec<DatabaseDef>,
    page_id: &str,
) -> Result<Vec<PageId>, CommandError> {
    let ids = page_subtree_ids(pages, page_id);
    if ids.is_empty() {
        return Err(CommandError("Page not found.".into()));
    }
    let id_set: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
    let mut files_to_remove = Vec::new();
    for p in pages.iter() {
        if id_set.contains(p.id.as_str())
            && let Some(rel) = &p.file_path
        {
            files_to_remove.push(rel.clone());
        }
    }
    pages.retain(|p| !id_set.contains(p.id.as_str()));
    for id in &ids {
        docs.remove(id);
        snapshots.remove(id);
        let block_json = vault_dir
            .join(".meteon")
            .join("blocks")
            .join(format!("{id}.json"));
        if block_json.exists() {
            let _ = fs::remove_file(&block_json);
        }
    }
    databases.retain(|d| !id_set.contains(d.id.as_str()));
    for rel in files_to_remove {
        if let Ok(safe) = validate_relative_path(&rel) {
            let full = vault_dir.join(safe);
            if full.exists() {
                fs::remove_file(&full).map_err(|e| CommandError(format!("Delete failed: {e}")))?;
            }
        }
    }
    let _ = remove_unreferenced_assets(vault_dir, pages, docs);
    Ok(ids)
}

/// Permanently delete all trashed pages and clean up stale files & unreferenced attachments.
pub fn empty_trash(
    vault_dir: &Path,
    pages: &mut Vec<PageMeta>,
    docs: &mut BTreeMap<PageId, BlockDoc>,
    snapshots: &mut BTreeMap<PageId, Vec<PageSnapshot>>,
    databases: &mut Vec<DatabaseDef>,
) -> Result<usize, CommandError> {
    let trashed_ids: Vec<PageId> = pages
        .iter()
        .filter(|p| p.trashed_at.is_some())
        .map(|p| p.id.clone())
        .collect();
    let mut removed = 0usize;
    for id in trashed_ids {
        if pages.iter().any(|p| p.id == id) {
            let deleted = delete_page_forever(vault_dir, pages, docs, snapshots, databases, &id)?;
            removed += deleted.len();
        }
    }
    Ok(removed)
}

pub fn unique_page_filename(existing: &[PageMeta], page_id: &str, title: &str) -> String {
    let slug = safe_filename(title);
    let short_id = &page_id[..page_id.len().min(8)];
    let candidate = format!("{slug}-{short_id}.md");
    let taken = |name: &str| {
        existing
            .iter()
            .any(|p| p.id != page_id && p.file_path.as_deref() == Some(name))
    };
    if !taken(&candidate) {
        return candidate;
    }
    for n in 2..1000 {
        let alt = format!("{slug}-{short_id}-{n}.md");
        if !taken(&alt) {
            return alt;
        }
    }
    format!("{slug}-{}.md", Uuid::new_v4())
}

pub fn remove_unreferenced_assets(
    vault_dir: &Path,
    pages: &[PageMeta],
    docs: &BTreeMap<PageId, BlockDoc>,
) -> std::io::Result<usize> {
    let mut haystack = String::new();
    for p in pages {
        if let Some(c) = &p.cover {
            haystack.push_str(c);
            haystack.push('\n');
        }
    }
    for doc in docs.values() {
        for b in &doc.blocks {
            haystack.push_str(&b.text);
            haystack.push('\n');
            if let Some(tid) = &b.target_id {
                haystack.push_str(tid);
                haystack.push('\n');
            }
        }
    }
    let mut removed = 0usize;
    for folder in ["assets", "attachments"] {
        let dir = vault_dir.join(folder);
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !haystack.contains(&name) {
                    fs::remove_file(&path)?;
                    removed += 1;
                }
            }
        }
    }
    Ok(removed)
}

/// Create a clean empty database with zero sample rows.
pub fn new_empty_database(name: &str, icon: &str, now: i64) -> DatabaseDef {
    let _ = now;
    DatabaseDef {
        id: format!("db-{}", Uuid::new_v4()),
        name: if name.trim().is_empty() {
            "Untitled database".into()
        } else {
            name.trim().into()
        },
        icon: icon.to_string(),
        active_view: DatabaseViewKind::Table,
        properties: Vec::new(),
        rows: Vec::new(),

        filters: Default::default(),
        sorts: Default::default(),
        group_by: Default::default(),
        color_rules: Default::default(),
        automations: Default::default(),
        description: String::new(),
        row_open_mode: crate::database::RowOpenMode::Peek,
        filter_expr: None,
        date_prop_id: None,
        timeline_end_prop_id: None,
        chart_prop_id: None,
        place_prop_id: None,
        column_totals: BTreeMap::new(),
    }
}

/// Add a database row with ONLY caller-supplied initial values (never hard-coded status/date).
pub fn add_database_row(
    db: &mut DatabaseDef,
    title: &str,
    initial_values: BTreeMap<String, PropValue>,
    now: i64,
) -> DatabaseRow {
    let row = DatabaseRow {
        id: format!("row-{}", Uuid::new_v4()),
        title: if title.trim().is_empty() {
            "Untitled".into()
        } else {
            title.trim().into()
        },
        values: initial_values,
        parent_row_id: None,
        created_at: now,
        updated_at: now,
    };
    db.rows.push(row.clone());
    row
}

// --- Phase 2: shortcuts, triggers, formatting, tables, columns, tabs, synced blocks, backlinks ---

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorTrigger {
    /// `/` slash command query (at start of block or after whitespace).
    Slash(String),
    /// `@` date or page mention query.
    Mention(String),
    /// `[[` page link query.
    WikiLink(String),
}

/// Detect Markdown block shortcuts typed at the start of a paragraph block.
/// Returns `(new_kind, remaining_text, checked)`.
pub fn apply_block_shortcut(text: &str) -> Option<(BlockKind, String, bool)> {
    if let Some(rest) = text.strip_prefix("#### ") {
        return Some((BlockKind::Heading4, rest.to_string(), false));
    }
    if let Some(rest) = text.strip_prefix("### ") {
        return Some((BlockKind::Heading3, rest.to_string(), false));
    }
    if let Some(rest) = text.strip_prefix("## ") {
        return Some((BlockKind::Heading2, rest.to_string(), false));
    }
    if let Some(rest) = text.strip_prefix("# ") {
        return Some((BlockKind::Heading1, rest.to_string(), false));
    }
    if let Some(rest) = text
        .strip_prefix("[x] ")
        .or_else(|| text.strip_prefix("[X] "))
    {
        return Some((BlockKind::Todo, rest.to_string(), true));
    }
    if let Some(rest) = text
        .strip_prefix("[] ")
        .or_else(|| text.strip_prefix("[ ] "))
    {
        return Some((BlockKind::Todo, rest.to_string(), false));
    }
    if let Some(rest) = text.strip_prefix("- ").or_else(|| text.strip_prefix("* ")) {
        return Some((BlockKind::BulletList, rest.to_string(), false));
    }
    if let Some(rest) = text.strip_prefix("1. ") {
        return Some((BlockKind::NumberedList, rest.to_string(), false));
    }
    if let Some(rest) = text.strip_prefix("!> ") {
        return Some((BlockKind::Callout, rest.to_string(), false));
    }
    if let Some(rest) = text.strip_prefix("> ").or_else(|| text.strip_prefix("\" ")) {
        return Some((BlockKind::Quote, rest.to_string(), false));
    }
    if text == "---" {
        return Some((BlockKind::Divider, String::new(), false));
    }
    if text == "```" {
        return Some((BlockKind::Code, String::new(), false));
    }
    if let Some(rest) = text.strip_prefix("$$ ") {
        return Some((BlockKind::Equation, rest.to_string(), false));
    }
    None
}

/// Detect active `/`, `@`, or `[[` inline picker trigger at the end of `text`.
pub fn detect_editor_trigger(text: &str) -> Option<EditorTrigger> {
    if let Some(idx) = text.rfind("[[") {
        let q = &text[idx + 2..];
        if !q.contains("]]") && q.len() <= 40 {
            return Some(EditorTrigger::WikiLink(q.to_string()));
        }
    }
    if text.starts_with('/') && !text.contains(' ') && text.len() <= 24 {
        return Some(EditorTrigger::Slash(text[1..].to_string()));
    }
    if let Some(idx) = text.rfind('@') {
        let before_ok = idx == 0 || text.as_bytes()[idx - 1].is_ascii_whitespace();
        let q = &text[idx + 1..];
        if before_ok && !q.contains(' ') && q.len() <= 32 {
            return Some(EditorTrigger::Mention(q.to_string()));
        }
    }
    None
}

pub fn set_block_color(
    doc: &mut BlockDoc,
    block_id: &str,
    color: Option<String>,
    bg_color: Option<String>,
) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    blk.style.color = color;
    blk.style.bg_color = bg_color;
    true
}

pub fn set_block_language(doc: &mut BlockDoc, block_id: &str, language: Option<String>) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    blk.language = language;
    true
}

pub fn set_code_wrap(doc: &mut BlockDoc, block_id: &str, wrap: bool) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    blk.wrap = wrap;
    true
}

pub fn set_block_caption_alt(
    doc: &mut BlockDoc,
    block_id: &str,
    caption: Option<String>,
    alt_text: Option<String>,
) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    blk.caption = caption;
    blk.alt_text = alt_text;
    true
}

pub fn convert_block_kind(doc: &mut BlockDoc, block_id: &str, new_kind: BlockKind) -> bool {
    let Some(idx) = doc.blocks.iter().position(|b| b.id == block_id) else {
        return false;
    };
    doc.turn_into(idx, new_kind)
}

pub fn duplicate_block_by_id(doc: &mut BlockDoc, block_id: &str) -> Option<String> {
    let idx = doc.blocks.iter().position(|b| b.id == block_id)?;
    let new_idx = doc.duplicate(idx)?;
    doc.blocks.get(new_idx).map(|b| b.id.clone())
}

// --- Table, Columns & Tabs helpers ---

pub fn table_add_row(doc: &mut BlockDoc, block_id: &str) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    let cols = blk.table_rows.first().map(|r| r.len()).unwrap_or(2).max(1);
    blk.table_rows.push(vec![String::new(); cols]);
    true
}

pub fn table_remove_row(doc: &mut BlockDoc, block_id: &str, row_idx: usize) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    if blk.table_rows.len() <= 1 || row_idx >= blk.table_rows.len() {
        return false;
    }
    blk.table_rows.remove(row_idx);
    true
}

pub fn table_add_col(doc: &mut BlockDoc, block_id: &str) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    if blk.table_rows.is_empty() {
        blk.table_rows.push(vec!["Column 1".into()]);
        return true;
    }
    let next_num = blk.table_rows[0].len() + 1;
    for (r_i, row) in blk.table_rows.iter_mut().enumerate() {
        if r_i == 0 && blk.kind == BlockKind::Table {
            row.push(format!("Column {next_num}"));
        } else {
            row.push(String::new());
        }
    }
    true
}

pub fn table_remove_col(doc: &mut BlockDoc, block_id: &str, col_idx: usize) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    let cols = blk.table_rows.first().map(|r| r.len()).unwrap_or(0);
    if cols <= 1 || col_idx >= cols {
        return false;
    }
    for row in &mut blk.table_rows {
        if col_idx < row.len() {
            row.remove(col_idx);
        }
    }
    true
}

pub fn table_set_cell(
    doc: &mut BlockDoc,
    block_id: &str,
    row_idx: usize,
    col_idx: usize,
    value: String,
) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    let Some(row) = blk.table_rows.get_mut(row_idx) else {
        return false;
    };
    let Some(cell) = row.get_mut(col_idx) else {
        return false;
    };
    *cell = value;
    true
}

pub fn table_move_row(doc: &mut BlockDoc, block_id: &str, from: usize, to: usize) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    if from >= blk.table_rows.len() || to >= blk.table_rows.len() || from == to {
        return false;
    }
    let row = blk.table_rows.remove(from);
    blk.table_rows.insert(to, row);
    true
}

pub fn table_toggle_header(doc: &mut BlockDoc, block_id: &str) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    blk.header_row = !blk.header_row;
    true
}

pub fn tab_add(doc: &mut BlockDoc, block_id: &str) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    let n = blk.table_rows.len() + 1;
    blk.table_rows.push(vec![format!("Tab {n}"), String::new()]);
    true
}

pub fn tab_remove(doc: &mut BlockDoc, block_id: &str, idx: usize) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    if blk.table_rows.len() <= 1 || idx >= blk.table_rows.len() {
        return false;
    }
    blk.table_rows.remove(idx);
    true
}

// --- Synced blocks ---

/// Propagate text from any synced block edit to its source and all synced copies.
/// Returns all `(page_id, block_id)` pairs that were updated.
pub fn sync_block_text(
    docs: &mut BTreeMap<PageId, BlockDoc>,
    source_id: &str,
    new_text: &str,
) -> Vec<(PageId, String)> {
    let mut updated = Vec::new();
    for (pid, doc) in docs.iter_mut() {
        for blk in &mut doc.blocks {
            if blk.kind == BlockKind::SyncedBlock
                && (blk.id == source_id || blk.target_id.as_deref() == Some(source_id))
            {
                blk.text = new_text.to_string();
                updated.push((pid.clone(), blk.id.clone()));
            }
        }
    }
    updated
}

pub fn synced_source_exists(docs: &BTreeMap<PageId, BlockDoc>, source_id: &str) -> bool {
    docs.values()
        .any(|d| d.blocks.iter().any(|b| b.id == source_id))
}

pub fn unsync_block(doc: &mut BlockDoc, block_id: &str) -> bool {
    let Some(blk) = doc.blocks.iter_mut().find(|b| b.id == block_id) else {
        return false;
    };
    blk.kind = BlockKind::Paragraph;
    blk.target_id = None;
    true
}

// --- Breadcrumbs, TOC, Backlinks, Page Links, Page Options ---

/// Full ancestor chain from root down to `page_id`'s direct parent (cycle-safe).
pub fn page_ancestors(pages: &[PageMeta], page_id: &str) -> Vec<(PageId, String)> {
    let mut chain = Vec::new();
    let mut seen = BTreeSet::new();
    seen.insert(page_id.to_string());
    let mut cur = pages
        .iter()
        .find(|p| p.id == page_id)
        .and_then(|p| p.parent_id.clone());
    while let Some(pid) = cur {
        if !seen.insert(pid.clone()) {
            break;
        }
        if let Some(meta) = pages.iter().find(|p| p.id == pid) {
            chain.push((meta.id.clone(), meta.display_title().to_string()));
            cur = meta.parent_id.clone();
        } else {
            break;
        }
    }
    chain.reverse();
    chain
}

/// Live heading list `(block_id, level 1..=4, title)` for `BlockKind::Contents`.
pub fn page_toc(doc: &BlockDoc) -> Vec<(String, u8, String)> {
    doc.blocks
        .iter()
        .filter_map(|b| {
            let lvl = match b.kind {
                BlockKind::Heading1 => 1,
                BlockKind::Heading2 | BlockKind::ToggleHeading => 2,
                BlockKind::Heading3 => 3,
                BlockKind::Heading4 => 4,
                _ => return None,
            };
            let title = if b.text.trim().is_empty() {
                "Untitled heading".to_string()
            } else {
                b.text.trim().to_string()
            };
            Some((b.id.clone(), lvl, title))
        })
        .collect()
}

/// Resolve a `PageLink` or `EmbeddedPage` block to a live page, or `None` if deleted/trashed.
pub fn resolve_page_link<'a>(pages: &'a [PageMeta], blk: &Block) -> Option<&'a PageMeta> {
    if let Some(tid) = blk.target_id.as_deref()
        && !tid.is_empty()
    {
        return pages.iter().find(|p| p.id == tid && p.trashed_at.is_none());
    }
    let needle = blk.text.trim().to_lowercase();
    if needle.is_empty() {
        return None;
    }
    pages
        .iter()
        .find(|p| p.trashed_at.is_none() && p.title.trim().to_lowercase() == needle)
}

/// Live backlinks pointing to `target_page_id` (by `target_id` or `[[Title]]`).
pub fn backlinks_for_page(
    pages: &[PageMeta],
    docs: &BTreeMap<PageId, BlockDoc>,
    target_page_id: &str,
) -> Vec<(PageId, String)> {
    let target_title = pages
        .iter()
        .find(|p| p.id == target_page_id)
        .map(|p| p.title.trim().to_lowercase())
        .unwrap_or_default();
    let wiki_needle = if target_title.is_empty() {
        String::new()
    } else {
        format!("[[{target_title}]]")
    };
    let mut found = Vec::new();
    for page in pages {
        if page.id == target_page_id || page.trashed_at.is_some() {
            continue;
        }
        if let Some(doc) = docs.get(&page.id) {
            let links_here = doc.blocks.iter().any(|b| {
                if matches!(b.kind, BlockKind::PageLink | BlockKind::EmbeddedPage)
                    && b.target_id.as_deref() == Some(target_page_id)
                {
                    return true;
                }
                if !wiki_needle.is_empty() && b.text.to_lowercase().contains(&wiki_needle) {
                    return true;
                }
                b.kind == BlockKind::PageLink
                    && !target_title.is_empty()
                    && b.text.trim().to_lowercase() == target_title
            });
            if links_here {
                found.push((page.id.clone(), page.display_title().to_string()));
            }
        }
    }
    found
}

pub fn set_page_options(
    pages: &mut [PageMeta],
    page_id: &str,
    small_text: Option<bool>,
    full_width: Option<bool>,
    font: Option<Option<crate::model::ReadingFont>>,
    now: i64,
) -> Result<(), CommandError> {
    ensure_page_editable(pages, page_id)?;
    let Some(p) = pages.iter_mut().find(|pg| pg.id == page_id) else {
        return Err(CommandError("Page not found".into()));
    };
    if let Some(st) = small_text {
        p.small_text = st;
    }
    if let Some(fw) = full_width {
        p.full_width = fw;
    }
    if let Some(f) = font {
        p.font = f;
    }
    p.updated_at = now;
    Ok(())
}

// --- Phase 3: tree flattening, recents, favorites reorder, comments, auto-snapshots, workspace delete guard ---

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRowItem {
    pub id: PageId,
    pub title: String,
    pub icon: Option<String>,
    pub depth: usize,
    pub has_children: bool,
    pub expanded: bool,
}

/// Flatten the live page tree recursively (cycle-safe, max depth 6).
pub fn flatten_page_tree(
    pages: &[PageMeta],
    expanded_ids: &[String],
    sort_manual: bool,
) -> Vec<TreeRowItem> {
    let mut live: Vec<&PageMeta> = pages.iter().filter(|p| p.is_live()).collect();
    if sort_manual {
        live.sort_by_key(|p| (p.order, p.display_title()));
    } else {
        live.sort_by_key(|p| (std::cmp::Reverse(p.updated_at), p.display_title()));
    }

    let live_ids: BTreeSet<&str> = live.iter().map(|p| p.id.as_str()).collect();
    let mut out = Vec::new();
    let mut visited = BTreeSet::new();

    fn walk(
        parent: Option<&str>,
        depth: usize,
        live: &[&PageMeta],
        expanded_ids: &[String],
        visited: &mut BTreeSet<String>,
        out: &mut Vec<TreeRowItem>,
    ) {
        if depth > 6 {
            return;
        }
        for pg in live {
            if pg.parent_id.as_deref() != parent {
                continue;
            }
            if !visited.insert(pg.id.clone()) {
                continue;
            }
            let has_children = live
                .iter()
                .any(|c| c.parent_id.as_deref() == Some(pg.id.as_str()) && c.id != pg.id);
            let expanded = expanded_ids.contains(&pg.id);
            out.push(TreeRowItem {
                id: pg.id.clone(),
                title: pg.display_title().to_string(),
                icon: pg.icon.clone(),
                depth,
                has_children,
                expanded,
            });
            if has_children && expanded {
                walk(
                    Some(pg.id.as_str()),
                    depth + 1,
                    live,
                    expanded_ids,
                    visited,
                    out,
                );
            }
        }
    }

    // Roots: parent_id is None OR parent is not in live_ids (orphans stay visible!).
    let roots: Vec<&PageMeta> = live
        .iter()
        .copied()
        .filter(|p| match p.parent_id.as_deref() {
            None => true,
            Some(pid) => !live_ids.contains(pid),
        })
        .collect();
    for root in roots {
        if !visited.insert(root.id.clone()) {
            continue;
        }
        let has_children = live
            .iter()
            .any(|c| c.parent_id.as_deref() == Some(root.id.as_str()) && c.id != root.id);
        let expanded = expanded_ids.contains(&root.id);
        out.push(TreeRowItem {
            id: root.id.clone(),
            title: root.display_title().to_string(),
            icon: root.icon.clone(),
            depth: 0,
            has_children,
            expanded,
        });
        if has_children && expanded {
            walk(
                Some(root.id.as_str()),
                1,
                &live,
                expanded_ids,
                &mut visited,
                &mut out,
            );
        }
    }
    out
}

/// Recent live pages ordered strictly by `last_opened_at` descending (falling back to `updated_at`).
pub fn recent_pages(pages: &[PageMeta], limit: usize) -> Vec<&PageMeta> {
    let mut live: Vec<&PageMeta> = pages.iter().filter(|p| p.is_live()).collect();
    live.sort_by_key(|p| std::cmp::Reverse(p.last_opened_at.unwrap_or(p.updated_at)));
    live.truncate(limit);
    live
}

/// Reorder a favorite page up (`delta = -1`) or down (`delta = 1`) among favorite pages.
pub fn move_favorite_page(pages: &mut [PageMeta], page_id: &str, delta: i32) -> bool {
    let mut fav_indices: Vec<(usize, i64)> = pages
        .iter()
        .enumerate()
        .filter(|(_, p)| p.is_live() && p.favorite)
        .map(|(i, p)| (i, p.order))
        .collect();
    fav_indices.sort_by_key(|x| x.1);
    let Some(pos) = fav_indices
        .iter()
        .position(|(i, _)| pages[*i].id == page_id)
    else {
        return false;
    };
    let next_pos = pos as i32 + delta;
    if next_pos < 0 || next_pos >= fav_indices.len() as i32 {
        return false;
    }
    let a = fav_indices[pos].0;
    let b = fav_indices[next_pos as usize].0;
    // Ensure distinct order values before swapping.
    for (rank, (idx, _)) in fav_indices.iter().enumerate() {
        pages[*idx].order = rank as i64;
    }
    let oa = pages[a].order;
    pages[a].order = pages[b].order;
    pages[b].order = oa;
    true
}

// --- Comments CRUD (locked-guarded) ---

pub fn add_page_comment(
    pages: &mut [PageMeta],
    page_id: &str,
    author: &str,
    body: &str,
    block_id: Option<String>,
    now: i64,
) -> Result<String, CommandError> {
    ensure_page_editable(pages, page_id)?;
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Err(CommandError("Comment cannot be empty".into()));
    }
    let Some(page) = pages.iter_mut().find(|p| p.id == page_id) else {
        return Err(CommandError("Page not found".into()));
    };
    let cid = format!("c-{}", Uuid::new_v4());
    page.comments.push(crate::model::LocalComment {
        id: cid.clone(),
        author: if author.trim().is_empty() {
            "You".into()
        } else {
            author.trim().to_string()
        },
        body: trimmed.to_string(),
        quote: None,
        created_at: now,
        resolved: false,
        block_id,
        replies: Vec::new(),
    });
    page.updated_at = now;
    Ok(cid)
}

pub fn reply_to_comment(
    pages: &mut [PageMeta],
    page_id: &str,
    comment_id: &str,
    author: &str,
    body: &str,
    now: i64,
) -> Result<(), CommandError> {
    ensure_page_editable(pages, page_id)?;
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Err(CommandError("Reply cannot be empty".into()));
    }
    let Some(comment) = pages
        .iter_mut()
        .find(|p| p.id == page_id)
        .and_then(|p| p.comments.iter_mut().find(|c| c.id == comment_id))
    else {
        return Err(CommandError("Comment not found".into()));
    };
    comment.replies.push(crate::model::LocalCommentReply {
        id: format!("r-{}", Uuid::new_v4()),
        author: if author.trim().is_empty() {
            "You".into()
        } else {
            author.trim().to_string()
        },
        body: trimmed.to_string(),
        created_at: now,
    });
    Ok(())
}

pub fn edit_comment(
    pages: &mut [PageMeta],
    page_id: &str,
    comment_id: &str,
    body: &str,
) -> Result<(), CommandError> {
    ensure_page_editable(pages, page_id)?;
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Err(CommandError("Comment cannot be empty".into()));
    }
    let Some(comment) = pages
        .iter_mut()
        .find(|p| p.id == page_id)
        .and_then(|p| p.comments.iter_mut().find(|c| c.id == comment_id))
    else {
        return Err(CommandError("Comment not found".into()));
    };
    comment.body = trimmed.to_string();
    Ok(())
}

pub fn delete_comment(
    pages: &mut [PageMeta],
    page_id: &str,
    comment_id: &str,
) -> Result<(), CommandError> {
    ensure_page_editable(pages, page_id)?;
    let Some(page) = pages.iter_mut().find(|p| p.id == page_id) else {
        return Err(CommandError("Page not found".into()));
    };
    let before = page.comments.len();
    page.comments.retain(|c| c.id != comment_id);
    if page.comments.len() == before {
        return Err(CommandError("Comment not found".into()));
    }
    Ok(())
}

pub fn set_comment_resolved(
    pages: &mut [PageMeta],
    page_id: &str,
    comment_id: &str,
    resolved: bool,
) -> Result<(), CommandError> {
    ensure_page_editable(pages, page_id)?;
    let Some(comment) = pages
        .iter_mut()
        .find(|p| p.id == page_id)
        .and_then(|p| p.comments.iter_mut().find(|c| c.id == comment_id))
    else {
        return Err(CommandError("Comment not found".into()));
    };
    comment.resolved = resolved;
    Ok(())
}

// --- Auto-snapshot & workspace delete guard ---

pub fn maybe_auto_snapshot(
    snapshots: &mut BTreeMap<PageId, Vec<crate::model::PageSnapshot>>,
    page: &PageMeta,
    doc: &BlockDoc,
    now: i64,
    min_interval_secs: i64,
) -> bool {
    let md = crate::markdown::serialize_blocks_markdown(doc);
    let list = snapshots.entry(page.id.clone()).or_default();
    if let Some(last) = list.last()
        && (now - last.saved_at < min_interval_secs
            || (last.title == page.title && last.markdown == md))
    {
        return false;
    }
    list.push(crate::model::PageSnapshot {
        id: Uuid::new_v4().to_string(),
        saved_at: now,
        title: page.title.clone(),
        markdown: md,
    });
    if list.len() > 40 {
        let drop_n = list.len() - 40;
        list.drain(0..drop_n);
    }
    true
}

pub fn can_delete_workspace(
    workspace_name: &str,
    typed_confirmation: &str,
    total_vaults: usize,
) -> Result<(), CommandError> {
    if total_vaults <= 1 {
        return Err(CommandError(
            "Cannot delete the only local workspace".into(),
        ));
    }
    if typed_confirmation.trim() != workspace_name.trim() {
        return Err(CommandError(
            "Type the exact workspace name to confirm deletion".into(),
        ));
    }
    Ok(())
}

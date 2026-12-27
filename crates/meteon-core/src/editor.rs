use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKind {
    Paragraph,
    Heading1,
    Heading2,
    Heading3,
    Heading4,
    BulletList,
    NumberedList,
    Todo,
    Toggle,
    ToggleHeading,
    Quote,
    Callout,
    Divider,
    Code,
    Equation,
    Diagram,
    Contents,
    Breadcrumb,
    Table,
    Columns,
    Tabs,
    Image,
    Pdf,
    Video,
    Audio,
    File,
    Bookmark,
    PageLink,
    EmbeddedPage,
    EmbeddedDatabase,
    CanvasEmbed,
    SyncedBlock,
    Button,
    DateMention,
}

impl BlockKind {
    pub fn label(self) -> &'static str {
        match self {
            BlockKind::Paragraph => "Text",
            BlockKind::Heading1 => "Heading 1",
            BlockKind::Heading2 => "Heading 2",
            BlockKind::Heading3 => "Heading 3",
            BlockKind::Heading4 => "Heading 4",
            BlockKind::BulletList => "Bulleted list",
            BlockKind::NumberedList => "Numbered list",
            BlockKind::Todo => "To-do list",
            BlockKind::Toggle => "Toggle list",
            BlockKind::ToggleHeading => "Toggle heading",
            BlockKind::Quote => "Quote",
            BlockKind::Callout => "Callout",
            BlockKind::Divider => "Divider",
            BlockKind::Code => "Code block",
            BlockKind::Equation => "Equation",
            BlockKind::Diagram => "Diagram",
            BlockKind::Contents => "Table of contents",
            BlockKind::Breadcrumb => "Breadcrumb",
            BlockKind::Table => "Table",
            BlockKind::Columns => "Columns",
            BlockKind::Tabs => "Tabs",
            BlockKind::Image => "Image",
            BlockKind::Pdf => "PDF attachment",
            BlockKind::Video => "Video",
            BlockKind::Audio => "Audio",
            BlockKind::File => "File attachment",
            BlockKind::Bookmark => "Bookmark",
            BlockKind::PageLink => "Page link",
            BlockKind::EmbeddedPage => "Embedded page",
            BlockKind::EmbeddedDatabase => "Embedded database",
            BlockKind::CanvasEmbed => "Canvas",
            BlockKind::SyncedBlock => "Synced block",
            BlockKind::Button => "Button",
            BlockKind::DateMention => "Date mention",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            BlockKind::Paragraph
            | BlockKind::Heading1
            | BlockKind::Heading2
            | BlockKind::Heading3
            | BlockKind::Heading4
            | BlockKind::BulletList
            | BlockKind::NumberedList
            | BlockKind::Todo
            | BlockKind::Toggle
            | BlockKind::ToggleHeading
            | BlockKind::Quote
            | BlockKind::Callout
            | BlockKind::Divider => "Basic blocks",
            BlockKind::Code
            | BlockKind::Equation
            | BlockKind::Diagram
            | BlockKind::Contents
            | BlockKind::Breadcrumb
            | BlockKind::Table
            | BlockKind::Columns
            | BlockKind::Tabs => "Structure & code",
            BlockKind::Image
            | BlockKind::Pdf
            | BlockKind::Video
            | BlockKind::Audio
            | BlockKind::File => "Media & files",
            _ => "Workspace & links",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub code: bool,
    pub highlight: bool,
    pub color: Option<String>,
    pub bg_color: Option<String>,
    pub link: Option<String>,
}

fn default_header_row() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Block {
    pub id: String,
    pub kind: BlockKind,
    pub text: String,
    pub checked: bool,
    pub expanded: bool,
    pub indent: u8,
    pub language: Option<String>,
    pub target_id: Option<String>,
    pub style: InlineStyle,
    pub table_rows: Vec<Vec<String>>,
    #[serde(default)]
    pub wrap: bool,
    #[serde(default = "default_header_row")]
    pub header_row: bool,
    #[serde(default)]
    pub caption: Option<String>,
    #[serde(default)]
    pub alt_text: Option<String>,
}

impl Block {
    pub fn new(kind: BlockKind, text: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            kind,
            text: text.into(),
            checked: false,
            expanded: true,
            indent: 0,
            language: None,
            target_id: None,
            style: InlineStyle::default(),
            table_rows: match kind {
                BlockKind::Table => vec![
                    vec!["Column 1".into(), "Column 2".into()],
                    vec![String::new(), String::new()],
                ],
                BlockKind::Columns => vec![vec![String::new(), String::new()]],
                BlockKind::Tabs => vec![
                    vec!["Tab 1".into(), String::new()],
                    vec!["Tab 2".into(), String::new()],
                ],
                _ => Vec::new(),
            },
            wrap: false,
            header_row: true,
            caption: None,
            alt_text: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockDoc {
    pub blocks: Vec<Block>,
}

impl BlockDoc {
    pub fn with_empty_paragraph() -> Self {
        Self {
            blocks: vec![Block::new(BlockKind::Paragraph, "")],
        }
    }

    pub fn insert_after(&mut self, index: Option<usize>, block: Block) -> usize {
        let pos = match index {
            Some(i) if i < self.blocks.len() => i + 1,
            _ => self.blocks.len(),
        };
        self.blocks.insert(pos, block);
        pos
    }

    pub fn remove(&mut self, index: usize) -> Option<Block> {
        if index < self.blocks.len() {
            let removed = self.blocks.remove(index);
            if self.blocks.is_empty() {
                self.blocks.push(Block::new(BlockKind::Paragraph, ""));
            }
            Some(removed)
        } else {
            None
        }
    }

    pub fn duplicate(&mut self, index: usize) -> Option<usize> {
        let mut copy = self.blocks.get(index)?.clone();
        copy.id = Uuid::new_v4().to_string();
        self.blocks.insert(index + 1, copy);
        Some(index + 1)
    }

    pub fn move_block(&mut self, from: usize, to: usize) -> bool {
        if from >= self.blocks.len() || to >= self.blocks.len() || from == to {
            return false;
        }
        let item = self.blocks.remove(from);
        self.blocks.insert(to, item);
        true
    }

    pub fn turn_into(&mut self, index: usize, kind: BlockKind) -> bool {
        if let Some(block) = self.blocks.get_mut(index) {
            block.kind = kind;
            if kind == BlockKind::Divider {
                block.text.clear();
            }
            if block.table_rows.is_empty() {
                match kind {
                    BlockKind::Table => {
                        block.table_rows = vec![
                            vec!["Column 1".into(), "Column 2".into()],
                            vec![String::new(), String::new()],
                        ];
                    }
                    BlockKind::Columns => {
                        block.table_rows = vec![vec![block.text.clone(), String::new()]];
                    }
                    BlockKind::Tabs => {
                        block.table_rows = vec![
                            vec!["Tab 1".into(), block.text.clone()],
                            vec!["Tab 2".into(), String::new()],
                        ];
                    }
                    _ => {}
                }
            }
            true
        } else {
            false
        }
    }

    pub fn indent(&mut self, index: usize, delta: i8) {
        if let Some(block) = self.blocks.get_mut(index) {
            let next = (block.indent as i8 + delta).clamp(0, 6);
            block.indent = next as u8;
        }
    }

    pub fn plain_text(&self) -> String {
        self.blocks
            .iter()
            .map(|b| b.text.as_str())
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn word_count(&self) -> usize {
        self.blocks
            .iter()
            .map(|b| b.text.split_whitespace().count())
            .sum()
    }
}

#[derive(Debug, Clone)]
pub struct SlashItem {
    pub kind: BlockKind,
    pub title: &'static str,
    pub description: &'static str,
    pub keywords: &'static [&'static str],
}

pub fn slash_commands() -> Vec<SlashItem> {
    vec![
        SlashItem {
            kind: BlockKind::Paragraph,
            title: "Text",
            description: "Plain writing block",
            keywords: &["p", "text", "paragraph"],
        },
        SlashItem {
            kind: BlockKind::Heading1,
            title: "Heading 1",
            description: "Large section heading",
            keywords: &["h1", "title"],
        },
        SlashItem {
            kind: BlockKind::Heading2,
            title: "Heading 2",
            description: "Medium section heading",
            keywords: &["h2", "subtitle"],
        },
        SlashItem {
            kind: BlockKind::Heading3,
            title: "Heading 3",
            description: "Small section heading",
            keywords: &["h3"],
        },
        SlashItem {
            kind: BlockKind::Todo,
            title: "To-do list",
            description: "Track tasks with checkboxes",
            keywords: &["todo", "task", "check"],
        },
        SlashItem {
            kind: BlockKind::BulletList,
            title: "Bulleted list",
            description: "Simple bullet item",
            keywords: &["bullet", "list", "ul"],
        },
        SlashItem {
            kind: BlockKind::NumberedList,
            title: "Numbered list",
            description: "Ordered list item",
            keywords: &["number", "ol"],
        },
        SlashItem {
            kind: BlockKind::Toggle,
            title: "Toggle list",
            description: "Collapsible detail block",
            keywords: &["toggle", "collapse"],
        },
        SlashItem {
            kind: BlockKind::Quote,
            title: "Quote",
            description: "Capture a highlight or citation",
            keywords: &["quote", "blockquote"],
        },
        SlashItem {
            kind: BlockKind::Callout,
            title: "Callout",
            description: "Emphasized note container",
            keywords: &["callout", "info", "note"],
        },
        SlashItem {
            kind: BlockKind::Divider,
            title: "Divider",
            description: "Visual horizontal line",
            keywords: &["hr", "line", "divider"],
        },
        SlashItem {
            kind: BlockKind::Code,
            title: "Code block",
            description: "Monospace code snippet",
            keywords: &["code", "snippet"],
        },
        SlashItem {
            kind: BlockKind::Equation,
            title: "Equation",
            description: "Mathematical formula",
            keywords: &["math", "latex", "eq"],
        },
        SlashItem {
            kind: BlockKind::Table,
            title: "Table",
            description: "Simple rows and columns",
            keywords: &["table", "grid"],
        },
        SlashItem {
            kind: BlockKind::PageLink,
            title: "Link to page",
            description: "Internal wiki reference",
            keywords: &["link", "page"],
        },
        SlashItem {
            kind: BlockKind::CanvasEmbed,
            title: "Canvas",
            description: "Embedded visual board",
            keywords: &["canvas", "board", "mindmap"],
        },
        SlashItem {
            kind: BlockKind::DateMention,
            title: "Date",
            description: "Insert a date stamp",
            keywords: &["date", "today"],
        },
    ]
}

pub fn filter_slash_commands(query: &str) -> Vec<SlashItem> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return slash_commands();
    }
    slash_commands()
        .into_iter()
        .filter(|item| {
            item.title.to_lowercase().contains(&q)
                || item.description.to_lowercase().contains(&q)
                || item.keywords.iter().any(|k| k.contains(&q))
        })
        .collect()
}

#[derive(Debug, Clone, Default)]
pub struct EditorHistory {
    undo_stack: Vec<BlockDoc>,
    redo_stack: Vec<BlockDoc>,
    max_entries: usize,
}

impl EditorHistory {
    pub fn new(max_entries: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_entries: max_entries.max(8),
        }
    }

    pub fn push(&mut self, snapshot: BlockDoc) {
        if self.undo_stack.last() == Some(&snapshot) {
            return;
        }
        self.undo_stack.push(snapshot);
        if self.undo_stack.len() > self.max_entries {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current: BlockDoc) -> Option<BlockDoc> {
        let prev = self.undo_stack.pop()?;
        self.redo_stack.push(current);
        Some(prev)
    }

    pub fn redo(&mut self, current: BlockDoc) -> Option<BlockDoc> {
        let next = self.redo_stack.pop()?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_crud_and_undo_redo_work() {
        let mut doc = BlockDoc::with_empty_paragraph();
        let mut hist = EditorHistory::new(50);
        hist.push(doc.clone());
        let idx = doc.insert_after(Some(0), Block::new(BlockKind::Heading1, "Hello"));
        assert_eq!(idx, 1);
        let dup = doc.duplicate(1).unwrap();
        assert_eq!(doc.blocks[dup].text, "Hello");
        doc.turn_into(dup, BlockKind::Todo);
        assert_eq!(doc.blocks[dup].kind, BlockKind::Todo);
        let prev = hist.undo(doc.clone()).unwrap();
        assert_eq!(prev.blocks.len(), 1);
        let redone = hist.redo(prev).unwrap();
        assert_eq!(redone.blocks.len(), 3);
    }

    #[test]
    fn slash_command_filter_matches_keywords() {
        let hits = filter_slash_commands("todo");
        assert!(!hits.is_empty());
        assert_eq!(hits[0].kind, BlockKind::Todo);
    }
}

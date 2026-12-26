use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::editor::BlockKind;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct InlineMarks {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub code: bool,
    pub color: Option<String>,
    pub bg_color: Option<String>,
    pub link: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkKind {
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Code,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSpan {
    pub text: String,
    pub marks: InlineMarks,
}

impl TextSpan {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            marks: InlineMarks::default(),
        }
    }

    pub fn char_len(&self) -> usize {
        self.text.chars().count()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSelection {
    pub block_id: String,
    /// Character offset of selection anchor (UTF-8 scalar index, not byte offset).
    pub anchor: usize,
    /// Character offset of active caret (UTF-8 scalar index, not byte offset).
    pub focus: usize,
    /// Active Android IME composing range `[start, end)`.
    pub composing: Option<(usize, usize)>,
}

impl TextSelection {
    pub fn ordered(&self) -> (usize, usize) {
        if self.anchor <= self.focus {
            (self.anchor, self.focus)
        } else {
            (self.focus, self.anchor)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RichBlock {
    pub id: String,
    pub kind: BlockKind,
    pub spans: Vec<TextSpan>,
    pub checked: bool,
    pub expanded: bool,
    pub indent: u8,
    pub language: Option<String>,
}

impl RichBlock {
    pub fn new(kind: BlockKind, text: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            kind,
            spans: vec![TextSpan::plain(text)],
            checked: false,
            expanded: true,
            indent: 0,
            language: None,
        }
    }

    pub fn plain_text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }

    pub fn char_len(&self) -> usize {
        self.spans.iter().map(TextSpan::char_len).sum()
    }

    /// Normalize adjacent spans with identical marks and drop empty spans (preserving at least one empty span).
    pub fn normalize(&mut self) {
        let mut out: Vec<TextSpan> = Vec::new();
        for span in self.spans.drain(..) {
            if span.text.is_empty() {
                continue;
            }
            if let Some(last) = out.last_mut()
                && last.marks == span.marks
            {
                last.text.push_str(&span.text);
                continue;
            }
            out.push(span);
        }
        if out.is_empty() {
            out.push(TextSpan::plain(""));
        }
        self.spans = out;
    }

    /// Toggle an inline mark strictly over the character range `[start, end)`.
    pub fn toggle_mark_in_range(&mut self, start: usize, end: usize, kind: MarkKind) {
        if start >= end {
            return;
        }
        let mut cursor = 0usize;
        let mut new_spans = Vec::new();
        let all_on = self.is_mark_active_for_range(start, end, kind);
        let target_val = !all_on;

        for span in self.spans.drain(..) {
            let chars: Vec<char> = span.text.chars().collect();
            let s_start = cursor;
            let s_end = cursor + chars.len();
            cursor = s_end;

            if s_end <= start || s_start >= end {
                new_spans.push(span);
                continue;
            }
            let local_start = start.saturating_sub(s_start);
            let local_end = (end.min(s_end)).saturating_sub(s_start);
            if local_start > 0 {
                new_spans.push(TextSpan {
                    text: chars[..local_start].iter().collect(),
                    marks: span.marks.clone(),
                });
            }
            let mut mid_marks = span.marks.clone();
            set_mark(&mut mid_marks, kind, target_val);
            new_spans.push(TextSpan {
                text: chars[local_start..local_end].iter().collect(),
                marks: mid_marks,
            });
            if local_end < chars.len() {
                new_spans.push(TextSpan {
                    text: chars[local_end..].iter().collect(),
                    marks: span.marks,
                });
            }
        }
        self.spans = new_spans;
        self.normalize();
    }

    pub fn is_mark_active_for_range(&self, start: usize, end: usize, kind: MarkKind) -> bool {
        if start >= end {
            return false;
        }
        let mut cursor = 0usize;
        let mut saw_any = false;
        for span in &self.spans {
            let len = span.char_len();
            let s_start = cursor;
            let s_end = cursor + len;
            cursor = s_end;
            if s_end <= start || s_start >= end || len == 0 {
                continue;
            }
            saw_any = true;
            if !get_mark(&span.marks, kind) {
                return false;
            }
        }
        saw_any
    }

    /// Apply link URL strictly over `[start, end)`.
    pub fn set_link_in_range(&mut self, start: usize, end: usize, url: Option<String>) {
        if start >= end {
            return;
        }
        let mut cursor = 0usize;
        let mut new_spans = Vec::new();
        for span in self.spans.drain(..) {
            let chars: Vec<char> = span.text.chars().collect();
            let s_start = cursor;
            let s_end = cursor + chars.len();
            cursor = s_end;
            if s_end <= start || s_start >= end {
                new_spans.push(span);
                continue;
            }
            let ls = start.saturating_sub(s_start);
            let le = (end.min(s_end)).saturating_sub(s_start);
            if ls > 0 {
                new_spans.push(TextSpan {
                    text: chars[..ls].iter().collect(),
                    marks: span.marks.clone(),
                });
            }
            let mut mid = span.marks.clone();
            mid.link = url.clone();
            new_spans.push(TextSpan {
                text: chars[ls..le].iter().collect(),
                marks: mid,
            });
            if le < chars.len() {
                new_spans.push(TextSpan {
                    text: chars[le..].iter().collect(),
                    marks: span.marks,
                });
            }
        }
        self.spans = new_spans;
        self.normalize();
    }

    /// Insert UTF-8 text (including Indic/emoji) at a character offset, inheriting local marks.
    pub fn insert_at(&mut self, offset: usize, text: &str) {
        if text.is_empty() {
            return;
        }
        let clamped = offset.min(self.char_len());
        let mut cursor = 0usize;
        let mut inserted = false;
        for span in &mut self.spans {
            let len = span.char_len();
            if !inserted && clamped <= cursor + len {
                let local = clamped - cursor;
                let byte_idx = span
                    .text
                    .char_indices()
                    .nth(local)
                    .map(|(b, _)| b)
                    .unwrap_or(span.text.len());
                span.text.insert_str(byte_idx, text);
                inserted = true;
            }
            cursor += len;
        }
        if !inserted {
            self.spans.push(TextSpan::plain(text));
        }
        self.normalize();
    }

    /// Delete characters in `[start, end)` safely across span boundaries and Unicode graphemes.
    pub fn delete_range(&mut self, start: usize, end: usize) {
        if start >= end {
            return;
        }
        let mut cursor = 0usize;
        let mut out = Vec::new();
        for span in self.spans.drain(..) {
            let chars: Vec<char> = span.text.chars().collect();
            let s_start = cursor;
            let s_end = cursor + chars.len();
            cursor = s_end;
            if s_end <= start || s_start >= end {
                out.push(span);
                continue;
            }
            let ls = start.saturating_sub(s_start);
            let le = (end.min(s_end)).saturating_sub(s_start);
            let mut kept: String = chars[..ls].iter().collect();
            kept.extend(&chars[le..]);
            if !kept.is_empty() {
                out.push(TextSpan {
                    text: kept,
                    marks: span.marks,
                });
            }
        }
        self.spans = out;
        self.normalize();
    }

    /// Serialize inline spans to clean Markdown preserving bold/italic/strike/code/link.
    pub fn to_markdown_inline(&self) -> String {
        let mut out = String::new();
        for s in &self.spans {
            let mut seg = s.text.clone();
            if s.marks.code {
                seg = format!("`{seg}`");
            } else {
                if s.marks.bold {
                    seg = format!("**{seg}**");
                }
                if s.marks.italic {
                    seg = format!("*{seg}*");
                }
                if s.marks.strikethrough {
                    seg = format!("~~{seg}~~");
                }
                if s.marks.underline {
                    seg = format!("<u>{seg}</u>");
                }
            }
            if let Some(url) = &s.marks.link {
                seg = format!("[{seg}]({url})");
            }
            out.push_str(&seg);
        }
        out
    }
}

fn get_mark(m: &InlineMarks, kind: MarkKind) -> bool {
    match kind {
        MarkKind::Bold => m.bold,
        MarkKind::Italic => m.italic,
        MarkKind::Underline => m.underline,
        MarkKind::Strikethrough => m.strikethrough,
        MarkKind::Code => m.code,
    }
}

fn set_mark(m: &mut InlineMarks, kind: MarkKind, val: bool) {
    match kind {
        MarkKind::Bold => m.bold = val,
        MarkKind::Italic => m.italic = val,
        MarkKind::Underline => m.underline = val,
        MarkKind::Strikethrough => m.strikethrough = val,
        MarkKind::Code => m.code = val,
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichDoc {
    pub blocks: Vec<RichBlock>,
}

impl RichDoc {
    pub fn insert_block_at(&mut self, index: usize, block: RichBlock) {
        let idx = index.min(self.blocks.len());
        self.blocks.insert(idx, block);
    }

    pub fn move_block(&mut self, from: usize, to: usize) {
        if from >= self.blocks.len() || to >= self.blocks.len() || from == to {
            return;
        }
        let b = self.blocks.remove(from);
        self.blocks.insert(to, b);
    }

    pub fn split_block(&mut self, block_idx: usize, char_offset: usize) -> Option<String> {
        let block = self.blocks.get_mut(block_idx)?;
        let full = block.plain_text();
        let chars: Vec<char> = full.chars().collect();
        let at = char_offset.min(chars.len());
        let right: String = chars[at..].iter().collect();
        block.delete_range(at, chars.len());
        let next = RichBlock::new(BlockKind::Paragraph, right);
        let new_id = next.id.clone();
        self.blocks.insert(block_idx + 1, next);
        Some(new_id)
    }

    pub fn indent_block(&mut self, idx: usize) {
        if let Some(b) = self.blocks.get_mut(idx) {
            b.indent = (b.indent + 1).min(6);
        }
    }

    pub fn outdent_block(&mut self, idx: usize) {
        if let Some(b) = self.blocks.get_mut(idx) {
            b.indent = b.indent.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_marks_strictly_to_selected_range_and_merges() {
        let mut b = RichBlock::new(BlockKind::Paragraph, "Hello world!");
        b.toggle_mark_in_range(6, 11, MarkKind::Bold);
        assert_eq!(b.spans.len(), 3);
        assert!(!b.spans[0].marks.bold);
        assert!(b.spans[1].marks.bold);
        assert_eq!(b.spans[1].text, "world");
        assert_eq!(b.to_markdown_inline(), "Hello **world**!");
        // Toggling same range again merges back into one plain span
        b.toggle_mark_in_range(6, 11, MarkKind::Bold);
        assert_eq!(b.spans.len(), 1);
        assert_eq!(b.plain_text(), "Hello world!");
    }

    #[test]
    fn handles_unicode_indic_and_emoji_editing() {
        let mut b = RichBlock::new(BlockKind::Paragraph, "नमस्ते 🚀");
        b.insert_at(6, " Meteon");
        assert_eq!(b.plain_text(), "नमस्ते Meteon 🚀");
        b.toggle_mark_in_range(7, 13, MarkKind::Italic);
        assert!(b.is_mark_active_for_range(7, 13, MarkKind::Italic));
        b.delete_range(13, 16);
        assert_eq!(b.plain_text(), "नमस्ते Meteon");
    }

    #[test]
    fn splits_moves_and_indents_blocks_preserving_ids() {
        let mut d = RichDoc::default();
        let b1 = RichBlock::new(BlockKind::Paragraph, "First second");
        let id1 = b1.id.clone();
        d.insert_block_at(0, b1);
        let id2 = d.split_block(0, 6).unwrap();
        assert_eq!(d.blocks[0].id, id1);
        assert_eq!(d.blocks[0].plain_text(), "First ");
        assert_eq!(d.blocks[1].id, id2);
        assert_eq!(d.blocks[1].plain_text(), "second");
        d.indent_block(1);
        assert_eq!(d.blocks[1].indent, 1);
        d.outdent_block(1);
        assert_eq!(d.blocks[1].indent, 0);
        d.move_block(1, 0);
        assert_eq!(d.blocks[0].id, id2);
    }

    #[test]
    fn links_and_code_marks_serialize_cleanly() {
        let mut b = RichBlock::new(BlockKind::Paragraph, "Read docs");
        b.set_link_in_range(5, 9, Some("https://example.invalid".into()));
        b.toggle_mark_in_range(0, 4, MarkKind::Code);
        assert_eq!(
            b.to_markdown_inline(),
            "`Read` [docs](https://example.invalid)"
        );
    }
}

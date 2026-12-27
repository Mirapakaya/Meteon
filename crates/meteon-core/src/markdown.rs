use std::collections::BTreeMap;

use crate::editor::{Block, BlockDoc, BlockKind};

#[derive(Debug, Clone, Default)]
pub struct ParsedMarkdown {
    pub frontmatter: BTreeMap<String, serde_yaml_ng::Value>,
    pub body: String,
}

pub fn split_frontmatter(raw: &str) -> ParsedMarkdown {
    let normalized = raw.replace("\r\n", "\n");
    if let Some(rest) = normalized.strip_prefix("---\n")
        && let Some(end_idx) = rest.find("\n---\n")
    {
        let yaml_str = &rest[..end_idx];
        let body = rest[end_idx + 5..].to_string();
        if let Ok(map) = serde_yaml_ng::from_str::<BTreeMap<String, serde_yaml_ng::Value>>(yaml_str)
        {
            return ParsedMarkdown {
                frontmatter: map,
                body,
            };
        }
    }
    ParsedMarkdown {
        frontmatter: BTreeMap::new(),
        body: normalized,
    }
}

pub fn join_frontmatter(
    frontmatter: &BTreeMap<String, serde_yaml_ng::Value>,
    body: &str,
) -> String {
    if frontmatter.is_empty() {
        return body.to_string();
    }
    let yaml = serde_yaml_ng::to_string(frontmatter).unwrap_or_default();
    let trimmed = yaml.trim_end();
    format!("---\n{trimmed}\n---\n{body}")
}

fn line_indent(line: &str) -> (u8, &str) {
    let spaces = line.bytes().take_while(|b| *b == b' ').count();
    let indent = (spaces / 2).min(6) as u8;
    (indent, line[spaces..].trim_end())
}

fn parse_md_link(rest: &str) -> Option<(&str, &str)> {
    let close_bracket = rest.find("](")?;
    let label = &rest[..close_bracket];
    let after = &rest[close_bracket + 2..];
    let close_paren = after.rfind(')')?;
    Some((label, &after[..close_paren]))
}

pub fn parse_markdown_blocks(markdown: &str) -> BlockDoc {
    let mut blocks = Vec::new();
    let lines = markdown
        .replace("\r\n", "\n")
        .lines()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if lines.is_empty() {
        return BlockDoc::with_empty_paragraph();
    }
    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        let (indent, rest_line) = line_indent(line);
        let trimmed = rest_line.trim();
        if trimmed.is_empty() {
            i += 1;
            continue;
        }
        if let Some(lang) = trimmed.strip_prefix("```") {
            let mut code_lines = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code_lines.push(lines[i].as_str());
                i += 1;
            }
            let lang_clean = lang.trim();
            let is_diagram = matches!(lang_clean, "mermaid" | "diagram" | "flowchart");
            let kind = if is_diagram {
                BlockKind::Diagram
            } else {
                BlockKind::Code
            };
            let mut b = Block::new(kind, code_lines.join("\n"));
            if !lang_clean.is_empty() {
                b.language = Some(lang_clean.to_string());
            }
            blocks.push(b);
            i += 1;
            continue;
        }
        if trimmed == "---" || trimmed == "***" {
            blocks.push(Block::new(BlockKind::Divider, ""));
        } else if trimmed == "[toc]" {
            blocks.push(Block::new(BlockKind::Contents, ""));
        } else if trimmed == "[breadcrumb]" {
            blocks.push(Block::new(BlockKind::Breadcrumb, ""));
        } else if let Some(inner) = trimmed
            .strip_prefix("<!-- meteon:")
            .and_then(|s| s.strip_suffix(" -->"))
        {
            if let Some(rest) = inner.strip_prefix("synced:") {
                let (id, text) = rest.split_once('|').unwrap_or((rest, ""));
                let mut b = Block::new(BlockKind::SyncedBlock, text);
                if !id.is_empty() {
                    b.target_id = Some(id.to_string());
                }
                blocks.push(b);
            } else if let Some(rest) = inner.strip_prefix("button:") {
                let (target, label) = rest.split_once('|').unwrap_or(("", rest));
                let mut b = Block::new(BlockKind::Button, label);
                if !target.is_empty() {
                    b.target_id = Some(target.to_string());
                }
                blocks.push(b);
            } else if let Some(id) = inner.strip_prefix("embed_page:") {
                let mut b = Block::new(BlockKind::EmbeddedPage, id);
                b.target_id = Some(id.to_string());
                blocks.push(b);
            } else if let Some(id) = inner.strip_prefix("embed_db:") {
                let mut b = Block::new(BlockKind::EmbeddedDatabase, id);
                b.target_id = Some(id.to_string());
                blocks.push(b);
            } else if let Some(id) = inner.strip_prefix("canvas:") {
                let mut b = Block::new(BlockKind::CanvasEmbed, id);
                b.target_id = Some(id.to_string());
                blocks.push(b);
            } else if let Some(json) = inner.strip_prefix("columns:") {
                let mut b = Block::new(BlockKind::Columns, "");
                if let Ok(cols) = serde_json::from_str::<Vec<String>>(json) {
                    b.table_rows = vec![cols];
                }
                blocks.push(b);
            } else if let Some(json) = inner.strip_prefix("tabs:") {
                let mut b = Block::new(BlockKind::Tabs, "");
                if let Ok(rows) = serde_json::from_str::<Vec<Vec<String>>>(json) {
                    b.table_rows = rows;
                }
                blocks.push(b);
            }
        } else if let Some(text) = trimmed.strip_prefix("#### ") {
            blocks.push(Block::new(BlockKind::Heading4, text));
        } else if let Some(text) = trimmed.strip_prefix("### ") {
            blocks.push(Block::new(BlockKind::Heading3, text));
        } else if let Some(text) = trimmed.strip_prefix("## ") {
            blocks.push(Block::new(BlockKind::Heading2, text));
        } else if let Some(text) = trimmed.strip_prefix("# ") {
            blocks.push(Block::new(BlockKind::Heading1, text));
        } else if let Some(rest) = trimmed
            .strip_prefix("- [x] ")
            .or_else(|| trimmed.strip_prefix("- [X] "))
        {
            let mut b = Block::new(BlockKind::Todo, rest);
            b.checked = true;
            b.indent = indent;
            blocks.push(b);
        } else if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
            let mut b = Block::new(BlockKind::Todo, rest);
            b.indent = indent;
            blocks.push(b);
        } else if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            let mut b = Block::new(BlockKind::BulletList, rest);
            b.indent = indent;
            blocks.push(b);
        } else if let Some(rest) = trimmed.strip_prefix("> [!NOTE] ") {
            let mut b = Block::new(BlockKind::Callout, rest);
            b.indent = indent;
            blocks.push(b);
        } else if let Some(rest) = trimmed.strip_prefix("> [#] ") {
            let mut b = Block::new(BlockKind::ToggleHeading, rest);
            b.expanded = true;
            b.indent = indent;
            blocks.push(b);
        } else if let Some(rest) = trimmed.strip_prefix("> [#>] ") {
            let mut b = Block::new(BlockKind::ToggleHeading, rest);
            b.expanded = false;
            b.indent = indent;
            blocks.push(b);
        } else if let Some(rest) = trimmed.strip_prefix("> [v] ") {
            let mut b = Block::new(BlockKind::Toggle, rest);
            b.expanded = true;
            b.indent = indent;
            blocks.push(b);
        } else if let Some(rest) = trimmed.strip_prefix("> [>] ") {
            let mut b = Block::new(BlockKind::Toggle, rest);
            b.expanded = false;
            b.indent = indent;
            blocks.push(b);
        } else if let Some(rest) = trimmed.strip_prefix("> ") {
            let mut b = Block::new(BlockKind::Quote, rest);
            b.indent = indent;
            blocks.push(b);
        } else if let Some(rest) = trimmed
            .strip_prefix("$$")
            .and_then(|s| s.strip_suffix("$$"))
        {
            blocks.push(Block::new(BlockKind::Equation, rest.trim()));
        } else if let Some(rest) = trimmed.strip_prefix("![")
            && let Some((alt, target)) = parse_md_link(rest)
        {
            let mut b = Block::new(BlockKind::Image, alt);
            if !target.is_empty() {
                b.target_id = Some(target.to_string());
            }
            if !alt.is_empty() {
                b.alt_text = Some(alt.to_string());
            }
            blocks.push(b);
        } else if let Some(rest) = trimmed.strip_prefix('[')
            && let Some((label, target)) = parse_md_link(rest)
            && let Some((kind, caption)) = match label {
                l if l.starts_with("video:") => {
                    Some((BlockKind::Video, l.trim_start_matches("video:").trim()))
                }
                l if l.starts_with("audio:") => {
                    Some((BlockKind::Audio, l.trim_start_matches("audio:").trim()))
                }
                l if l.starts_with("pdf:") => {
                    Some((BlockKind::Pdf, l.trim_start_matches("pdf:").trim()))
                }
                l if l.starts_with("file:") => {
                    Some((BlockKind::File, l.trim_start_matches("file:").trim()))
                }
                l if l.starts_with("bookmark:") => Some((
                    BlockKind::Bookmark,
                    l.trim_start_matches("bookmark:").trim(),
                )),
                _ => None,
            }
        {
            let mut b = Block::new(kind, caption);
            if !target.is_empty() {
                b.target_id = Some(target.to_string());
            }
            blocks.push(b);
        } else if let Some(pos) = trimmed
            .find(". ")
            .filter(|&p| p > 0 && trimmed[..p].chars().all(|c| c.is_ascii_digit()))
        {
            let mut b = Block::new(BlockKind::NumberedList, &trimmed[pos + 2..]);
            b.indent = indent;
            blocks.push(b);
        } else if let Some(inner) = trimmed
            .strip_prefix("[[")
            .and_then(|s| s.strip_suffix("]]"))
        {
            let (target, label) = inner.split_once('|').unwrap_or(("", inner));
            let mut b = Block::new(BlockKind::PageLink, label);
            if !target.is_empty() {
                b.target_id = Some(target.to_string());
            }
            blocks.push(b);
        } else if let Some(rest) = trimmed.strip_prefix('@')
            && !rest.is_empty()
            && !rest.contains(' ')
        {
            blocks.push(Block::new(BlockKind::DateMention, rest));
        } else if trimmed.starts_with('|') && trimmed.ends_with('|') {
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].trim().starts_with('|') {
                let row_str = lines[i].trim().trim_matches('|');
                let cells = row_str
                    .split('|')
                    .map(|c| c.trim().to_string())
                    .collect::<Vec<_>>();
                let is_sep = cells
                    .iter()
                    .all(|c| c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '));
                if !is_sep {
                    rows.push(cells);
                }
                i += 1;
            }
            let mut b = Block::new(BlockKind::Table, "");
            if !rows.is_empty() {
                b.table_rows = rows;
            }
            blocks.push(b);
            continue;
        } else {
            let mut b = Block::new(BlockKind::Paragraph, trimmed);
            b.indent = indent;
            blocks.push(b);
        }
        i += 1;
    }
    if blocks.is_empty() {
        BlockDoc::with_empty_paragraph()
    } else {
        BlockDoc { blocks }
    }
}

pub fn serialize_blocks_markdown(doc: &BlockDoc) -> String {
    let mut out = Vec::new();
    let ordinals = crate::commands::numbered_list_ordinals(doc);
    for (idx, block) in doc.blocks.iter().enumerate() {
        let pad = "  ".repeat(block.indent as usize);
        match block.kind {
            BlockKind::Paragraph => out.push(format!("{pad}{}", block.text)),
            BlockKind::Heading1 => out.push(format!("# {}", block.text)),
            BlockKind::Heading2 => out.push(format!("## {}", block.text)),
            BlockKind::Heading3 => out.push(format!("### {}", block.text)),
            BlockKind::Heading4 => out.push(format!("#### {}", block.text)),
            BlockKind::BulletList => out.push(format!("{pad}- {}", block.text)),
            BlockKind::NumberedList => {
                let num = ordinals[idx].unwrap_or(1);
                out.push(format!("{pad}{num}. {}", block.text));
            }
            BlockKind::Todo => {
                let mark = if block.checked { "x" } else { " " };
                out.push(format!("{pad}- [{mark}] {}", block.text));
            }
            BlockKind::Toggle => {
                let marker = if block.expanded { "v" } else { ">" };
                out.push(format!("{pad}> [{marker}] {}", block.text));
            }
            BlockKind::ToggleHeading => {
                let marker = if block.expanded { "#" } else { "#>" };
                out.push(format!("{pad}> [{marker}] {}", block.text));
            }
            BlockKind::Quote => out.push(format!("{pad}> {}", block.text)),
            BlockKind::Callout => out.push(format!("{pad}> [!NOTE] {}", block.text)),
            BlockKind::Divider => out.push("---".to_string()),
            BlockKind::Contents => out.push("[toc]".to_string()),
            BlockKind::Breadcrumb => out.push("[breadcrumb]".to_string()),
            BlockKind::Code => {
                let lang = block.language.as_deref().unwrap_or("");
                out.push(format!("```{lang}\n{}\n```", block.text));
            }
            BlockKind::Diagram => {
                let lang = block.language.as_deref().unwrap_or("mermaid");
                out.push(format!("```{lang}\n{}\n```", block.text));
            }
            BlockKind::Equation => out.push(format!("$${}$$", block.text)),
            BlockKind::Table => {
                if let Some(head) = block.table_rows.first() {
                    let mut table_lines = vec![format!("| {} |", head.join(" | "))];
                    let sep = head.iter().map(|_| "---").collect::<Vec<_>>().join(" | ");
                    table_lines.push(format!("| {sep} |"));
                    for row in block.table_rows.iter().skip(1) {
                        table_lines.push(format!("| {} |", row.join(" | ")));
                    }
                    out.push(table_lines.join("\n"));
                }
            }
            BlockKind::Columns => {
                let cols = block.table_rows.first().cloned().unwrap_or_default();
                let json = serde_json::to_string(&cols).unwrap_or_else(|_| "[]".into());
                out.push(format!("<!-- meteon:columns:{json} -->"));
            }
            BlockKind::Tabs => {
                let json = serde_json::to_string(&block.table_rows).unwrap_or_else(|_| "[]".into());
                out.push(format!("<!-- meteon:tabs:{json} -->"));
            }
            BlockKind::Image => {
                let alt = block.alt_text.as_deref().unwrap_or(&block.text);
                let target = block.target_id.as_deref().unwrap_or("");
                out.push(format!("![{alt}]({target})"));
            }
            BlockKind::Video => {
                let target = block.target_id.as_deref().unwrap_or("");
                out.push(format!("[video:{}]({target})", block.text));
            }
            BlockKind::Audio => {
                let target = block.target_id.as_deref().unwrap_or("");
                out.push(format!("[audio:{}]({target})", block.text));
            }
            BlockKind::Pdf => {
                let target = block.target_id.as_deref().unwrap_or("");
                out.push(format!("[pdf:{}]({target})", block.text));
            }
            BlockKind::File => {
                let target = block.target_id.as_deref().unwrap_or("");
                out.push(format!("[file:{}]({target})", block.text));
            }
            BlockKind::Bookmark => {
                let target = block.target_id.as_deref().unwrap_or("");
                out.push(format!("[bookmark:{}]({target})", block.text));
            }
            BlockKind::PageLink => {
                if let Some(tid) = block.target_id.as_deref()
                    && !tid.is_empty()
                {
                    out.push(format!("[[{tid}|{}]]", block.text));
                } else {
                    out.push(format!("[[{}]]", block.text));
                }
            }
            BlockKind::EmbeddedPage => {
                let tid = block.target_id.as_deref().unwrap_or(&block.text);
                out.push(format!("<!-- meteon:embed_page:{tid} -->"));
            }
            BlockKind::EmbeddedDatabase => {
                let tid = block.target_id.as_deref().unwrap_or(&block.text);
                out.push(format!("<!-- meteon:embed_db:{tid} -->"));
            }
            BlockKind::CanvasEmbed => {
                let tid = block.target_id.as_deref().unwrap_or(&block.text);
                out.push(format!("<!-- meteon:canvas:{tid} -->"));
            }
            BlockKind::SyncedBlock => {
                let tid = block.target_id.as_deref().unwrap_or(&block.id);
                out.push(format!("<!-- meteon:synced:{tid}|{} -->", block.text));
            }
            BlockKind::Button => {
                let tid = block.target_id.as_deref().unwrap_or("");
                out.push(format!("<!-- meteon:button:{tid}|{} -->", block.text));
            }
            BlockKind::DateMention => out.push(format!("@{}", block.text)),
        }
    }
    out.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_unknown_frontmatter_keys() {
        let raw = "---\ntitle: Note\ncustom_key: hello\n---\n# Heading\n\n- [x] Done\n";
        let parsed = split_frontmatter(raw);
        assert_eq!(
            parsed
                .frontmatter
                .get("custom_key")
                .and_then(|v| v.as_str()),
            Some("hello")
        );
        let doc = parse_markdown_blocks(&parsed.body);
        assert_eq!(doc.blocks.len(), 2);
        assert_eq!(doc.blocks[0].kind, BlockKind::Heading1);
        assert!(doc.blocks[1].checked);
        let roundtrip = join_frontmatter(&parsed.frontmatter, &serialize_blocks_markdown(&doc));
        assert!(roundtrip.contains("custom_key: hello"));
        assert!(roundtrip.contains("- [x] Done"));
    }
}

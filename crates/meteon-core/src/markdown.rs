use crate::editor::{Block, BlockDoc, BlockKind};
use std::collections::BTreeMap;

pub const MANAGED_KEYS: &[&str] = &["title", "icon", "kind", "tags", "tag", "database", "cover"];

#[derive(Debug, Clone, Default)]
pub struct ParsedPageFile {
    pub frontmatter: BTreeMap<String, serde_yaml_ng::Value>,
    pub body: String,
}

pub fn split_frontmatter(input: &str) -> ParsedPageFile {
    let normalized = input.replace("\r\n", "\n");
    if let Some(rest) = normalized.strip_prefix("---\n") {
        if let Some(end) = rest.find("\n---\n") {
            let yaml_str = &rest[..end];
            let body = rest[end + 5..].to_string();
            let frontmatter =
                serde_yaml_ng::from_str::<BTreeMap<String, serde_yaml_ng::Value>>(yaml_str)
                    .unwrap_or_default();
            return ParsedPageFile { frontmatter, body };
        } else if let Some(yaml_str) = rest.strip_suffix("\n---") {
            let frontmatter =
                serde_yaml_ng::from_str::<BTreeMap<String, serde_yaml_ng::Value>>(yaml_str)
                    .unwrap_or_default();
            return ParsedPageFile {
                frontmatter,
                body: String::new(),
            };
        }
    }
    ParsedPageFile {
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

pub fn parse_markdown_blocks(markdown: &str) -> BlockDoc {
    let mut blocks = Vec::new();
    let mut lines = markdown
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
        let trimmed = line.trim();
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
            let mut b = Block::new(BlockKind::Code, code_lines.join("\n"));
            let lang_clean = lang.trim();
            if !lang_clean.is_empty() {
                b.language = Some(lang_clean.to_string());
            }
            blocks.push(b);
            i += 1;
            continue;
        }
        if trimmed == "---" || trimmed == "***" {
            blocks.push(Block::new(BlockKind::Divider, ""));
        } else if let Some(text) = trimmed.strip_prefix("# ") {
            blocks.push(Block::new(BlockKind::Heading1, text));
        } else if let Some(text) = trimmed.strip_prefix("## ") {
            blocks.push(Block::new(BlockKind::Heading2, text));
        } else if let Some(text) = trimmed.strip_prefix("### ") {
            blocks.push(Block::new(BlockKind::Heading3, text));
        } else if let Some(rest) = trimmed
            .strip_prefix("- [x] ")
            .or_else(|| trimmed.strip_prefix("- [X] "))
        {
            let mut b = Block::new(BlockKind::Todo, rest);
            b.checked = true;
            blocks.push(b);
        } else if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
            blocks.push(Block::new(BlockKind::Todo, rest));
        } else if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            blocks.push(Block::new(BlockKind::BulletList, rest));
        } else if let Some(rest) = trimmed.strip_prefix("> ") {
            blocks.push(Block::new(BlockKind::Quote, rest));
        } else if let Some(rest) = trimmed
            .strip_prefix("$$")
            .and_then(|s| s.strip_suffix("$$"))
        {
            blocks.push(Block::new(BlockKind::Equation, rest.trim()));
        } else if let Some(pos) = trimmed
            .find(". ")
            .filter(|&p| p > 0 && trimmed[..p].chars().all(|c| c.is_ascii_digit()))
        {
            blocks.push(Block::new(BlockKind::NumberedList, &trimmed[pos + 2..]));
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
            let indent = (line.chars().take_while(|c| *c == ' ').count() / 2).min(6) as u8;
            let mut b = Block::new(BlockKind::Paragraph, trimmed);
            b.indent = indent;
            blocks.push(b);
        }
        i += 1;
    }
    if blocks.is_empty() {
        lines.clear();
        BlockDoc::with_empty_paragraph()
    } else {
        BlockDoc { blocks }
    }
}

pub fn serialize_blocks_markdown(doc: &BlockDoc) -> String {
    let mut out = Vec::new();
    let mut num = 1usize;
    for block in &doc.blocks {
        let pad = "  ".repeat(block.indent as usize);
        if block.kind != BlockKind::NumberedList {
            num = 1;
        }
        match block.kind {
            BlockKind::Paragraph => out.push(format!("{pad}{}", block.text)),
            BlockKind::Heading1 => out.push(format!("# {}", block.text)),
            BlockKind::Heading2 => out.push(format!("## {}", block.text)),
            BlockKind::Heading3 => out.push(format!("### {}", block.text)),
            BlockKind::BulletList => out.push(format!("{pad}- {}", block.text)),
            BlockKind::NumberedList => {
                out.push(format!("{pad}{num}. {}", block.text));
                num += 1;
            }
            BlockKind::Todo => {
                let mark = if block.checked { "x" } else { " " };
                out.push(format!("{pad}- [{mark}] {}", block.text));
            }
            BlockKind::Toggle => out.push(format!("{pad}> {}", block.text)),
            BlockKind::Quote => out.push(format!("> {}", block.text)),
            BlockKind::Callout => out.push(format!("> [!NOTE] {}", block.text)),
            BlockKind::Divider => out.push("---".to_string()),
            BlockKind::Code => {
                let lang = block.language.as_deref().unwrap_or("");
                out.push(format!("```{lang}\n{}\n```", block.text));
            }
            BlockKind::Equation => out.push(format!("$${}$$", block.text)),
            BlockKind::Table => {
                if let Some(head) = block.table_rows.first() {
                    out.push(format!("| {} |", head.join(" | ")));
                    let sep = head.iter().map(|_| "---").collect::<Vec<_>>().join(" | ");
                    out.push(format!("| {sep} |"));
                    for row in block.table_rows.iter().skip(1) {
                        out.push(format!("| {} |", row.join(" | ")));
                    }
                }
            }
            BlockKind::PageLink => out.push(format!("[[{}]]", block.text)),
            BlockKind::DateMention => out.push(format!("@{}", block.text)),
            _ => out.push(format!("{pad}{}", block.text)),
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

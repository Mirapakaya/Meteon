use crate::database::DatabaseDef;
use crate::editor::BlockDoc;
use crate::model::{PageId, PageMeta};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub page_id: PageId,
    pub title: String,
    pub snippet: String,
    pub score: i32,
    pub match_source: String,
    pub locked_redacted: bool,
    pub is_database: bool,
}

pub fn search_pages(
    pages: &[PageMeta],
    docs: &BTreeMap<PageId, BlockDoc>,
    query: &str,
) -> Vec<SearchHit> {
    search_workspace(pages, docs, &[], query)
}

/// Privacy-safe workspace search across titles, unlocked block content, unlocked
/// comments, file names, tags, and database row titles.
///
/// Locked or encrypted pages are matched by title/tags/filename ONLY — their body
/// text and comments are never indexed or exposed in snippets.
pub fn search_workspace(
    pages: &[PageMeta],
    docs: &BTreeMap<PageId, BlockDoc>,
    databases: &[DatabaseDef],
    query: &str,
) -> Vec<SearchHit> {
    let raw = query.trim();
    if raw.is_empty() {
        return Vec::new();
    }
    let lower = raw.to_lowercase();
    let terms = lower.split_whitespace().collect::<Vec<_>>();
    let mut hits = Vec::new();

    for page in pages {
        if !page.is_live() {
            continue;
        }
        let restricted = page.locked || page.encrypted;
        let title_l = page.display_title().to_lowercase();
        let file_l = page.file_path.as_deref().unwrap_or("").to_lowercase();
        let body = if restricted {
            String::new()
        } else {
            docs.get(&page.id)
                .map(BlockDoc::plain_text)
                .unwrap_or_default()
        };
        let body_l = body.to_lowercase();
        let comments_text = if restricted {
            String::new()
        } else {
            page.comments
                .iter()
                .flat_map(|c| {
                    std::iter::once(c.body.as_str())
                        .chain(c.replies.iter().map(|r| r.body.as_str()))
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        let comments_l = comments_text.to_lowercase();
        let tags_l = page
            .tags
            .iter()
            .map(|t| t.to_lowercase())
            .collect::<Vec<_>>();

        let mut score = 0i32;
        let mut ok = true;
        let mut source = "title";
        for term in &terms {
            if let Some(excluded) = term.strip_prefix('-') {
                if !excluded.is_empty()
                    && (title_l.contains(excluded)
                        || body_l.contains(excluded)
                        || comments_l.contains(excluded))
                {
                    ok = false;
                    break;
                }
                continue;
            }
            if let Some(tag) = term.strip_prefix('#') {
                if tags_l.iter().any(|t| t.contains(tag)) {
                    score += 40;
                    source = "tag";
                } else {
                    ok = false;
                    break;
                }
                continue;
            }
            if title_l.contains(term) {
                score += 60;
            } else if !restricted && body_l.contains(term) {
                score += 20;
                if source == "title" {
                    source = "body";
                }
            } else if !restricted && comments_l.contains(term) {
                score += 18;
                if source == "title" {
                    source = "comment";
                }
            } else if !file_l.is_empty() && file_l.contains(term) {
                score += 15;
                if source == "title" {
                    source = "file";
                }
            } else if fuzzy_subseq(&title_l, term) {
                score += 10;
            } else {
                ok = false;
                break;
            }
        }
        if ok && score > 0 {
            let needle = terms[0].trim_start_matches('#');
            let snippet = if restricted {
                String::new()
            } else if source == "comment" {
                comments_text
                    .lines()
                    .find(|l| l.to_lowercase().contains(needle))
                    .unwrap_or("")
                    .chars()
                    .take(120)
                    .collect()
            } else {
                body.lines()
                    .find(|l| l.to_lowercase().contains(needle))
                    .or_else(|| body.lines().next())
                    .unwrap_or("")
                    .chars()
                    .take(120)
                    .collect()
            };
            hits.push(SearchHit {
                page_id: page.id.clone(),
                title: page.display_title().to_string(),
                snippet,
                score,
                match_source: source.to_string(),
                locked_redacted: restricted,
                is_database: false,
            });
        }
    }

    for db in databases {
        let db_name_l = db.name.to_lowercase();
        let all_match_db = terms
            .iter()
            .filter(|t| !t.starts_with('-') && !t.starts_with('#'))
            .all(|t| db_name_l.contains(t));
        if all_match_db && !terms.is_empty() && terms.iter().any(|t| !t.starts_with('-')) {
            hits.push(SearchHit {
                page_id: db.id.clone(),
                title: db.name.clone(),
                snippet: format!("Database · {} rows", db.rows.len()),
                score: 50,
                match_source: "database".to_string(),
                locked_redacted: false,
                is_database: true,
            });
        }
        for row in &db.rows {
            let rt_l = row.title.to_lowercase();
            let row_match = terms.iter().all(|t| {
                if let Some(ex) = t.strip_prefix('-') {
                    ex.is_empty() || !rt_l.contains(ex)
                } else {
                    rt_l.contains(t.trim_start_matches('#'))
                }
            });
            if row_match && !terms.is_empty() && terms.iter().any(|t| !t.starts_with('-')) {
                hits.push(SearchHit {
                    page_id: db.id.clone(),
                    title: row.title.clone(),
                    snippet: format!("Row in {}", db.name),
                    score: 35,
                    match_source: "database".to_string(),
                    locked_redacted: false,
                    is_database: true,
                });
            }
        }
    }

    hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.title.cmp(&b.title)));
    hits
}

fn fuzzy_subseq(haystack: &str, needle: &str) -> bool {
    let mut chars = haystack.chars();
    for nc in needle.chars() {
        if !chars.any(|hc| hc == nc) {
            return false;
        }
    }
    !needle.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::{Block, BlockKind};
    use crate::model::PageKind;

    #[test]
    fn searches_title_tags_and_exclusions() {
        let p1 = PageMeta {
            id: "1".into(),
            parent_id: None,
            title: "Kyoto Trip".into(),
            icon: None,
            cover: None,
            kind: PageKind::Page,
            tags: vec!["travel".into()],
            favorite: false,
            locked: false,
            encrypted: false,
            archived_at: None,
            trashed_at: None,
            daily_date: None,
            order: 0,
            created_at: 0,
            updated_at: 0,
            last_opened_at: None,
            extra_frontmatter: BTreeMap::new(),
            file_path: None,
            comments: Vec::new(),
            small_text: false,
            full_width: false,
            font: None,
        };
        let docs = BTreeMap::from([(
            "1".into(),
            BlockDoc {
                blocks: vec![Block::new(BlockKind::Paragraph, "Temple walk at sunrise")],
            },
        )]);
        assert_eq!(
            search_pages(std::slice::from_ref(&p1), &docs, "#travel kyoto").len(),
            1
        );
        assert_eq!(search_pages(&[p1], &docs, "kyoto -sunrise").len(), 0);
    }
}

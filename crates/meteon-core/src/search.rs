use crate::editor::BlockDoc;
use crate::model::{PageId, PageMeta};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub page_id: PageId,
    pub title: String,
    pub snippet: String,
    pub score: i32,
}

pub fn search_pages(
    pages: &[PageMeta],
    docs: &BTreeMap<PageId, BlockDoc>,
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
        let title_l = page.display_title().to_lowercase();
        let body = docs
            .get(&page.id)
            .map(BlockDoc::plain_text)
            .unwrap_or_default();
        let body_l = body.to_lowercase();
        let tags_l = page
            .tags
            .iter()
            .map(|t| t.to_lowercase())
            .collect::<Vec<_>>();

        let mut score = 0i32;
        let mut ok = true;
        for term in &terms {
            if let Some(excluded) = term.strip_prefix('-') {
                if !excluded.is_empty() && (title_l.contains(excluded) || body_l.contains(excluded))
                {
                    ok = false;
                    break;
                }
                continue;
            }
            if let Some(tag) = term.strip_prefix('#') {
                if tags_l.iter().any(|t| t.contains(tag)) {
                    score += 40;
                } else {
                    ok = false;
                    break;
                }
                continue;
            }
            if title_l.contains(term) {
                score += 60;
            } else if body_l.contains(term) {
                score += 20;
            } else if fuzzy_subseq(&title_l, term) {
                score += 10;
            } else {
                ok = false;
                break;
            }
        }
        if ok && score > 0 {
            let snippet = body
                .lines()
                .find(|l| l.to_lowercase().contains(terms[0].trim_start_matches('#')))
                .or_else(|| body.lines().next())
                .unwrap_or("")
                .chars()
                .take(120)
                .collect();
            hits.push(SearchHit {
                page_id: page.id.clone(),
                title: page.display_title().to_string(),
                snippet,
                score,
            });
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

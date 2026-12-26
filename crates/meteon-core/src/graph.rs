use crate::editor::BlockDoc;
use crate::model::{PageId, PageMeta};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub struct GraphEdge {
    pub from: PageId,
    pub to: PageId,
}

#[derive(Debug, Clone, Default)]
pub struct LinkGraph {
    pub edges: Vec<GraphEdge>,
    pub backlinks: BTreeMap<PageId, Vec<PageId>>,
}

pub fn extract_wiki_links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        if let Some(end) = after.find("]]") {
            let target = after[..end].split('|').next().unwrap_or("").trim();
            if !target.is_empty() {
                out.push(target.to_string());
            }
            rest = &after[end + 2..];
        } else {
            break;
        }
    }
    out
}

pub fn build_graph(pages: &[PageMeta], docs: &BTreeMap<PageId, BlockDoc>) -> LinkGraph {
    let mut title_to_id = BTreeMap::new();
    for p in pages {
        if p.is_live() {
            title_to_id.insert(p.display_title().to_lowercase(), p.id.clone());
        }
    }
    let mut seen = BTreeSet::new();
    let mut edges = Vec::new();
    let mut backlinks: BTreeMap<PageId, Vec<PageId>> = BTreeMap::new();

    for p in pages {
        if !p.is_live() {
            continue;
        }
        if let Some(doc) = docs.get(&p.id) {
            for link in extract_wiki_links(&doc.plain_text()) {
                if let Some(target_id) = title_to_id.get(&link.to_lowercase())
                    && target_id != &p.id
                    && seen.insert((p.id.clone(), target_id.clone()))
                {
                    edges.push(GraphEdge {
                        from: p.id.clone(),
                        to: target_id.clone(),
                    });
                    backlinks
                        .entry(target_id.clone())
                        .or_default()
                        .push(p.id.clone());
                }
            }
        }
    }
    LinkGraph { edges, backlinks }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wiki_links() {
        assert_eq!(
            extract_wiki_links("See [[Roadmap|Q1]] and [[Travel Log]]"),
            vec!["Roadmap", "Travel Log"]
        );
    }
}

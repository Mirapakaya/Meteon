use crate::editor::BlockDoc;
use crate::model::{PageId, PageMeta};
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::TAU;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphEdge {
    pub from: PageId,
    pub to: PageId,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkGraph {
    pub edges: Vec<GraphEdge>,
    pub backlinks: BTreeMap<PageId, Vec<PageId>>,
    pub outlinks: BTreeMap<PageId, Vec<PageId>>,
    pub broken_links: Vec<(PageId, String)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GraphSummary {
    pub node_count: usize,
    pub edge_count: usize,
    pub orphans: Vec<PageId>,
    pub degrees: BTreeMap<PageId, (usize, usize)>,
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
    let mut seen_broken = BTreeSet::new();
    let mut edges = Vec::new();
    let mut backlinks: BTreeMap<PageId, Vec<PageId>> = BTreeMap::new();
    let mut outlinks: BTreeMap<PageId, Vec<PageId>> = BTreeMap::new();
    let mut broken_links = Vec::new();

    for p in pages {
        if !p.is_live() {
            continue;
        }
        if let Some(doc) = docs.get(&p.id) {
            for link in extract_wiki_links(&doc.plain_text()) {
                let key = link.to_lowercase();
                if let Some(target_id) = title_to_id.get(&key) {
                    if target_id != &p.id && seen.insert((p.id.clone(), target_id.clone())) {
                        edges.push(GraphEdge {
                            from: p.id.clone(),
                            to: target_id.clone(),
                        });
                        backlinks
                            .entry(target_id.clone())
                            .or_default()
                            .push(p.id.clone());
                        outlinks
                            .entry(p.id.clone())
                            .or_default()
                            .push(target_id.clone());
                    }
                } else if seen_broken.insert((p.id.clone(), key)) {
                    broken_links.push((p.id.clone(), link));
                }
            }
        }
    }
    LinkGraph {
        edges,
        backlinks,
        outlinks,
        broken_links,
    }
}

impl LinkGraph {
    pub fn summarize(&self, pages: &[PageMeta]) -> GraphSummary {
        let live: Vec<&PageMeta> = pages.iter().filter(|p| p.is_live()).collect();
        let mut degrees = BTreeMap::new();
        let mut orphans = Vec::new();
        for p in &live {
            let in_d = self.backlinks.get(&p.id).map_or(0, Vec::len);
            let out_d = self.outlinks.get(&p.id).map_or(0, Vec::len);
            degrees.insert(p.id.clone(), (in_d, out_d));
            if in_d == 0 && out_d == 0 {
                orphans.push(p.id.clone());
            }
        }
        GraphSummary {
            node_count: live.len(),
            edge_count: self.edges.len(),
            orphans,
            degrees,
        }
    }

    pub fn neighbors_of(&self, page_id: &str) -> BTreeSet<PageId> {
        let mut set = BTreeSet::new();
        set.insert(page_id.to_string());
        if let Some(ins) = self.backlinks.get(page_id) {
            for id in ins {
                set.insert(id.clone());
            }
        }
        if let Some(outs) = self.outlinks.get(page_id) {
            for id in outs {
                set.insert(id.clone());
            }
        }
        set
    }
}

/// Deterministic radial node placement suited for both Global and Local graph views.
pub fn layout_nodes(
    node_ids: &[PageId],
    center_id: Option<&str>,
    width: f32,
    height: f32,
) -> BTreeMap<PageId, (f32, f32)> {
    let mut pos = BTreeMap::new();
    let cx = width * 0.5;
    let cy = height * 0.5;
    if node_ids.is_empty() {
        return pos;
    }
    if node_ids.len() == 1 {
        pos.insert(node_ids[0].clone(), (cx, cy));
        return pos;
    }
    let rx = (width * 0.36).max(60.0);
    let ry = (height * 0.35).max(52.0);
    let ring: Vec<&PageId> = if let Some(cid) = center_id
        && node_ids.iter().any(|x| x == cid)
    {
        pos.insert(cid.to_string(), (cx, cy));
        node_ids.iter().filter(|x| x.as_str() != cid).collect()
    } else {
        node_ids.iter().collect()
    };
    let n = ring.len().max(1);
    for (i, id) in ring.into_iter().enumerate() {
        let angle = -std::f32::consts::FRAC_PI_2 + (i as f32 / n as f32) * TAU;
        pos.insert(id.clone(), (cx + angle.cos() * rx, cy + angle.sin() * ry));
    }
    pos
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

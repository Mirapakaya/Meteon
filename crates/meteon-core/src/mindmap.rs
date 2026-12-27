use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::canvas::{CanvasDoc, CanvasEdge, CanvasNode};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MindMapNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub text: String,
    pub color: String,
    pub collapsed: bool,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct MindMapDoc {
    pub id: String,
    pub title: String,
    pub nodes: Vec<MindMapNode>,
}

impl MindMapDoc {
    pub fn new(id: String, title: String) -> Self {
        Self {
            id,
            title: title.clone(),
            nodes: vec![MindMapNode {
                id: "root".into(),
                parent_id: None,
                text: title,
                color: "#2783DE".into(),
                collapsed: false,
                x: 40.0,
                y: 120.0,
            }],
        }
    }

    pub fn add_child(&mut self, parent_id: &str, id: String, text: String, color: String) {
        if !self.nodes.iter().any(|n| n.id == parent_id) {
            return;
        }
        self.nodes.push(MindMapNode {
            id,
            parent_id: Some(parent_id.to_string()),
            text,
            color,
            collapsed: false,
            x: 0.0,
            y: 0.0,
        });
        if let Some(p) = self.nodes.iter_mut().find(|n| n.id == parent_id) {
            p.collapsed = false;
        }
        self.auto_layout();
    }

    pub fn rename_node(&mut self, id: &str, text: &str) -> bool {
        if let Some(n) = self.nodes.iter_mut().find(|n| n.id == id) {
            n.text = text.to_string();
            if n.parent_id.is_none() {
                self.title = text.to_string();
            }
            true
        } else {
            false
        }
    }

    pub fn set_node_color(&mut self, id: &str, color: &str) -> bool {
        if let Some(n) = self.nodes.iter_mut().find(|n| n.id == id) {
            n.color = color.to_string();
            true
        } else {
            false
        }
    }

    pub fn depth_of(&self, id: &str) -> usize {
        let map: BTreeMap<&str, Option<&str>> = self
            .nodes
            .iter()
            .map(|n| (n.id.as_str(), n.parent_id.as_deref()))
            .collect();
        let mut depth = 0usize;
        let mut cur = map.get(id).copied().flatten();
        while let Some(pid) = cur {
            depth += 1;
            if depth > self.nodes.len() {
                break;
            }
            cur = map.get(pid).copied().flatten();
        }
        depth
    }

    pub fn has_children(&self, id: &str) -> bool {
        self.nodes
            .iter()
            .any(|n| n.parent_id.as_deref() == Some(id))
    }

    pub fn toggle_collapsed(&mut self, id: &str) {
        if let Some(n) = self.nodes.iter_mut().find(|n| n.id == id) {
            n.collapsed = !n.collapsed;
        }
        self.auto_layout();
    }

    pub fn remove_subtree(&mut self, id: &str) {
        if self
            .nodes
            .iter()
            .any(|n| n.id == id && n.parent_id.is_none())
        {
            return; // keep root
        }
        let mut to_remove = vec![id.to_string()];
        let mut idx = 0;
        while idx < to_remove.len() {
            let cur = to_remove[idx].clone();
            for n in &self.nodes {
                if n.parent_id.as_deref() == Some(cur.as_str()) && !to_remove.contains(&n.id) {
                    to_remove.push(n.id.clone());
                }
            }
            idx += 1;
        }
        self.nodes.retain(|n| !to_remove.contains(&n.id));
        self.auto_layout();
    }

    /// Deterministic horizontal tree layout honoring collapsed branches.
    pub fn auto_layout(&mut self) {
        let mut children: BTreeMap<Option<String>, Vec<usize>> = BTreeMap::new();
        for (i, n) in self.nodes.iter().enumerate() {
            children.entry(n.parent_id.clone()).or_default().push(i);
        }
        let mut cursor_y = 24.0_f32;
        fn place(
            idx: usize,
            depth: usize,
            nodes: &mut [MindMapNode],
            children: &BTreeMap<Option<String>, Vec<usize>>,
            cursor_y: &mut f32,
        ) {
            nodes[idx].x = 24.0 + depth as f32 * 210.0;
            if nodes[idx].collapsed {
                nodes[idx].y = *cursor_y;
                *cursor_y += 92.0;
                return;
            }
            let id = nodes[idx].id.clone();
            if let Some(kids) = children.get(&Some(id)) {
                if kids.is_empty() {
                    nodes[idx].y = *cursor_y;
                    *cursor_y += 92.0;
                    return;
                }
                let start = *cursor_y;
                for &k in kids {
                    place(k, depth + 1, nodes, children, cursor_y);
                }
                let end = *cursor_y - 92.0;
                nodes[idx].y = (start + end) * 0.5;
            } else {
                nodes[idx].y = *cursor_y;
                *cursor_y += 92.0;
            }
        }
        if let Some(roots) = children.get(&None) {
            for &r in roots {
                place(r, 0, &mut self.nodes, &children, &mut cursor_y);
            }
        }
    }

    pub fn visible_nodes(&self) -> Vec<&MindMapNode> {
        let map: BTreeMap<&str, &MindMapNode> =
            self.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
        let mut out = Vec::new();
        fn visit<'a>(
            id: &str,
            nodes: &'a [MindMapNode],
            map: &BTreeMap<&str, &'a MindMapNode>,
            out: &mut Vec<&'a MindMapNode>,
        ) {
            if let Some(n) = map.get(id) {
                out.push(*n);
                if !n.collapsed {
                    for child in nodes {
                        if child.parent_id.as_deref() == Some(id) {
                            visit(&child.id, nodes, map, out);
                        }
                    }
                }
            }
        }
        for n in &self.nodes {
            if n.parent_id.is_none() {
                visit(&n.id, &self.nodes, &map, &mut out);
            }
        }
        out
    }

    pub fn to_canvas_doc(&self) -> CanvasDoc {
        let visible = self.visible_nodes();
        let nodes = visible
            .iter()
            .map(|n| CanvasNode {
                id: n.id.clone(),
                kind: "text".into(),
                text: n.text.clone(),
                x: n.x,
                y: n.y,
                width: 170.0,
                height: 64.0,
                color: Some(n.color.clone()),
            })
            .collect();
        let edges = visible
            .iter()
            .filter_map(|n| {
                n.parent_id.as_ref().map(|pid| CanvasEdge {
                    id: format!("e-{pid}-{}", n.id),
                    from_node: pid.clone(),
                    to_node: n.id.clone(),
                    label: None,
                })
            })
            .collect();
        CanvasDoc {
            nodes,
            edges,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mindmap_layout_collapse_and_canvas_export() {
        let mut mm = MindMapDoc::new("mm1".into(), "Launch".into());
        mm.add_child("root", "c1".into(), "Core".into(), "#448361".into());
        mm.add_child("c1", "c1a".into(), "Storage".into(), "#D9730D".into());
        assert_eq!(mm.visible_nodes().len(), 3);
        assert_eq!(mm.depth_of("c1a"), 2);
        mm.toggle_collapsed("c1");
        assert_eq!(mm.visible_nodes().len(), 2);
        let canvas = mm.to_canvas_doc();
        assert_eq!(canvas.nodes.len(), 2);
        assert_eq!(canvas.edges.len(), 1);
        mm.remove_subtree("c1");
        assert_eq!(mm.nodes.len(), 1);
    }
}

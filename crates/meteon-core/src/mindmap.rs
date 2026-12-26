use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::canvas::{CanvasDoc, CanvasEdge, CanvasNode};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MindMapNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub text: String,
    pub color: String,
    pub collapsed: bool,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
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
                color: "#529CCA".into(),
                collapsed: false,
                x: 40.0,
                y: 120.0,
            }],
        }
    }

    pub fn add_child(&mut self, parent_id: &str, id: String, text: String, color: String) {
        self.nodes.push(MindMapNode {
            id,
            parent_id: Some(parent_id.to_string()),
            text,
            color,
            collapsed: false,
            x: 0.0,
            y: 0.0,
        });
        self.auto_layout();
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
                if n.parent_id.as_deref() == Some(cur.as_str()) {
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
        let mut cursor_y = 40.0_f32;
        fn place(
            idx: usize,
            depth: usize,
            nodes: &mut [MindMapNode],
            children: &BTreeMap<Option<String>, Vec<usize>>,
            cursor_y: &mut f32,
        ) {
            nodes[idx].x = 40.0 + depth as f32 * 220.0;
            if nodes[idx].collapsed {
                nodes[idx].y = *cursor_y;
                *cursor_y += 72.0;
                return;
            }
            let id = nodes[idx].id.clone();
            if let Some(kids) = children.get(&Some(id)) {
                if kids.is_empty() {
                    nodes[idx].y = *cursor_y;
                    *cursor_y += 72.0;
                    return;
                }
                let start = *cursor_y;
                for &k in kids {
                    place(k, depth + 1, nodes, children, cursor_y);
                }
                let end = *cursor_y - 72.0;
                nodes[idx].y = (start + end) * 0.5;
            } else {
                nodes[idx].y = *cursor_y;
                *cursor_y += 72.0;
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
        self.nodes
            .iter()
            .filter(|n| {
                let mut cur = n.parent_id.as_deref();
                while let Some(pid) = cur {
                    if let Some(parent) = map.get(pid) {
                        if parent.collapsed {
                            return false;
                        }
                        cur = parent.parent_id.as_deref();
                    } else {
                        break;
                    }
                }
                true
            })
            .collect()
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
                width: 180.0,
                height: 54.0,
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
        mm.toggle_collapsed("c1");
        assert_eq!(mm.visible_nodes().len(), 2);
        let canvas = mm.to_canvas_doc();
        assert_eq!(canvas.nodes.len(), 2);
        assert_eq!(canvas.edges.len(), 1);
        mm.remove_subtree("c1");
        assert_eq!(mm.nodes.len(), 1);
    }
}

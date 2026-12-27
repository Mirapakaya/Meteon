use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanvasNode {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanvasEdge {
    pub id: String,
    #[serde(rename = "fromNode")]
    pub from_node: String,
    #[serde(rename = "toNode")]
    pub to_node: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StrokePoint {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HandwritingStroke {
    pub id: String,
    pub points: Vec<StrokePoint>,
    pub color: String,
    pub width: f32,
    pub eraser: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CanvasDoc {
    pub nodes: Vec<CanvasNode>,
    pub edges: Vec<CanvasEdge>,
    #[serde(default)]
    pub strokes: Vec<HandwritingStroke>,
    #[serde(skip)]
    pub redo_strokes: Vec<HandwritingStroke>,
}

impl CanvasDoc {
    pub fn add_node(&mut self, kind: &str, text: &str, x: f32, y: f32) -> String {
        let id = Uuid::new_v4().to_string();
        self.nodes.push(CanvasNode {
            id: id.clone(),
            kind: kind.to_string(),
            x,
            y,
            width: 180.0,
            height: 92.0,
            text: text.to_string(),
            color: None,
        });
        id
    }

    pub fn update_node_text(&mut self, id: &str, text: &str) -> bool {
        if let Some(n) = self.nodes.iter_mut().find(|n| n.id == id) {
            n.text = text.to_string();
            true
        } else {
            false
        }
    }

    pub fn set_node_color(&mut self, id: &str, color: Option<String>) -> bool {
        if let Some(n) = self.nodes.iter_mut().find(|n| n.id == id) {
            n.color = color;
            true
        } else {
            false
        }
    }

    pub fn move_node(&mut self, id: &str, dx: f32, dy: f32) {
        if let Some(n) = self.nodes.iter_mut().find(|n| n.id == id) {
            n.x = (n.x + dx).max(0.0);
            n.y = (n.y + dy).max(0.0);
        }
    }

    pub fn resize_node(&mut self, id: &str, width: f32, height: f32) {
        if let Some(n) = self.nodes.iter_mut().find(|n| n.id == id) {
            n.width = width.clamp(88.0, 360.0);
            n.height = height.clamp(52.0, 280.0);
        }
    }

    pub fn duplicate_node(&mut self, id: &str) -> Option<String> {
        let src = self.nodes.iter().find(|n| n.id == id)?.clone();
        let new_id = Uuid::new_v4().to_string();
        self.nodes.push(CanvasNode {
            id: new_id.clone(),
            kind: src.kind,
            x: src.x + 28.0,
            y: src.y + 28.0,
            width: src.width,
            height: src.height,
            text: src.text,
            color: src.color,
        });
        Some(new_id)
    }

    pub fn delete_node(&mut self, id: &str) {
        self.nodes.retain(|n| n.id != id);
        self.edges.retain(|e| e.from_node != id && e.to_node != id);
    }

    pub fn connect(&mut self, from: &str, to: &str, label: Option<String>) {
        if from == to {
            return;
        }
        let exists =
            self.nodes.iter().any(|n| n.id == from) && self.nodes.iter().any(|n| n.id == to);
        if !exists {
            return;
        }
        let dup = self
            .edges
            .iter()
            .any(|e| e.from_node == from && e.to_node == to);
        if dup {
            return;
        }
        self.edges.push(CanvasEdge {
            id: Uuid::new_v4().to_string(),
            from_node: from.to_string(),
            to_node: to.to_string(),
            label,
        });
    }

    pub fn delete_edge(&mut self, edge_id: &str) -> bool {
        let before = self.edges.len();
        self.edges.retain(|e| e.id != edge_id);
        self.edges.len() != before
    }

    pub fn bounds(&self) -> (f32, f32) {
        let mut max_x = 340.0_f32;
        let mut max_y = 320.0_f32;
        for n in &self.nodes {
            max_x = max_x.max(n.x + n.width + 24.0);
            max_y = max_y.max(n.y + n.height + 24.0);
        }
        (max_x, max_y)
    }

    pub fn add_stroke(&mut self, stroke: HandwritingStroke) {
        self.strokes.push(stroke);
        self.redo_strokes.clear();
    }

    pub fn undo_stroke(&mut self) -> bool {
        if let Some(s) = self.strokes.pop() {
            self.redo_strokes.push(s);
            true
        } else {
            false
        }
    }

    pub fn redo_stroke(&mut self) -> bool {
        if let Some(s) = self.redo_strokes.pop() {
            self.strokes.push(s);
            true
        } else {
            false
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_canvas_roundtrip() {
        let mut c = CanvasDoc::default();
        let a = c.add_node("text", "Start", 0.0, 0.0);
        let b = c.add_node("text", "End", 260.0, 0.0);
        c.connect(&a, &b, Some("next".into()));
        let json = c.to_json().unwrap();
        let parsed = CanvasDoc::from_json(&json).unwrap();
        assert_eq!(parsed.nodes.len(), 2);
        assert_eq!(parsed.edges.len(), 1);
    }

    #[test]
    fn canvas_node_ops_and_handwriting_undo_redo() {
        let mut c = CanvasDoc::default();
        let a = c.add_node("sticky", "Idea", 10.0, 20.0);
        c.move_node(&a, 40.0, -5.0);
        c.resize_node(&a, 300.0, 140.0);
        let dup = c.duplicate_node(&a).unwrap();
        c.connect(&a, &dup, None);
        assert_eq!(c.nodes[0].x, 50.0);
        assert_eq!(c.nodes[0].width, 300.0);
        assert_eq!(c.nodes.len(), 2);
        c.delete_node(&dup);
        assert_eq!(c.nodes.len(), 1);
        assert!(c.edges.is_empty());

        c.add_stroke(HandwritingStroke {
            id: "s1".into(),
            points: vec![
                StrokePoint {
                    x: 0.0,
                    y: 0.0,
                    pressure: 0.5,
                },
                StrokePoint {
                    x: 10.0,
                    y: 12.0,
                    pressure: 0.8,
                },
            ],
            color: "#529CCA".into(),
            width: 3.0,
            eraser: false,
        });
        assert_eq!(c.strokes.len(), 1);
        assert!(c.undo_stroke());
        assert!(c.strokes.is_empty());
        assert!(c.redo_stroke());
        assert_eq!(c.strokes.len(), 1);
    }
}

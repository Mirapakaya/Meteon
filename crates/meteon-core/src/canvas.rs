use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasEdge {
    pub id: String,
    #[serde(rename = "fromNode")]
    pub from_node: String,
    #[serde(rename = "toNode")]
    pub to_node: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CanvasDoc {
    pub nodes: Vec<CanvasNode>,
    pub edges: Vec<CanvasEdge>,
}

impl CanvasDoc {
    pub fn add_node(&mut self, kind: &str, text: &str, x: f32, y: f32) -> String {
        let id = Uuid::new_v4().to_string();
        self.nodes.push(CanvasNode {
            id: id.clone(),
            kind: kind.to_string(),
            x,
            y,
            width: 200.0,
            height: 110.0,
            text: text.to_string(),
            color: None,
        });
        id
    }

    pub fn connect(&mut self, from: &str, to: &str, label: Option<String>) {
        self.edges.push(CanvasEdge {
            id: Uuid::new_v4().to_string(),
            from_node: from.to_string(),
            to_node: to.to_string(),
            label,
        });
    }

    pub fn to_json_canvas(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }

    pub fn from_json_canvas(raw: &str) -> Result<Self, String> {
        serde_json::from_str(raw).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_canvas_roundtrip() {
        let mut c = CanvasDoc::default();
        let a = c.add_node("text", "Core idea", 0.0, 0.0);
        let b = c.add_node("text", "Next step", 260.0, 0.0);
        c.connect(&a, &b, Some("leads to".into()));
        let json = c.to_json_canvas().unwrap();
        let parsed = CanvasDoc::from_json_canvas(&json).unwrap();
        assert_eq!(parsed.nodes.len(), 2);
        assert_eq!(parsed.edges.len(), 1);
    }
}

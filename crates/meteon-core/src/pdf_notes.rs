use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::storage::atomic_write_bytes;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PdfHighlight {
    pub id: String,
    pub page_index: usize,
    pub quote: String,
    pub note: String,
    pub color: String,
    /// Normalized bounding box [x, y, w, h] in 0.0..=1.0 page coordinates.
    pub rect: [f32; 4],
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PdfStickyNote {
    pub id: String,
    pub page_index: usize,
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PdfAnnotationDoc {
    pub pdf_rel_path: String,
    pub page_count: usize,
    pub highlights: Vec<PdfHighlight>,
    pub sticky_notes: Vec<PdfStickyNote>,
    pub extracted_pages: Vec<String>,
}

impl PdfAnnotationDoc {
    pub fn search_text(&self, query: &str) -> Vec<(usize, String)> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for (idx, body) in self.extracted_pages.iter().enumerate() {
            if let Some(pos) = body.to_lowercase().find(&q) {
                let start_char = body[..pos].chars().count().saturating_sub(24);
                let match_chars = body[pos..pos + q.len()].chars().count();
                let snippet: String = body
                    .chars()
                    .skip(start_char)
                    .take(match_chars + 56)
                    .collect();
                hits.push((idx, snippet));
            }
        }
        hits
    }

    pub fn sidecar_dir(vault_dir: &Path) -> PathBuf {
        vault_dir.join(".meteon").join("pdf-notes")
    }

    pub fn sidecar_path(vault_dir: &Path, pdf_rel_path: &str) -> PathBuf {
        let safe: String = pdf_rel_path
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect();
        Self::sidecar_dir(vault_dir).join(format!("{safe}.json"))
    }

    pub fn list_sidecars(vault_dir: &Path) -> Vec<String> {
        let dir = Self::sidecar_dir(vault_dir);
        let Ok(entries) = fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json")
                && let Ok(bytes) = fs::read(&p)
                && let Ok(doc) = serde_json::from_slice::<Self>(&bytes)
                && !doc.pdf_rel_path.trim().is_empty()
            {
                out.push(doc.pdf_rel_path);
            }
        }
        out.sort();
        out.dedup();
        out
    }

    pub fn save(&self, vault_dir: &Path) -> Result<(), String> {
        let path = Self::sidecar_path(vault_dir, &self.pdf_rel_path);
        if let Some(p) = path.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        atomic_write_bytes(&path, &json)
    }

    pub fn load(vault_dir: &Path, pdf_rel_path: &str) -> Self {
        let path = Self::sidecar_path(vault_dir, pdf_rel_path);
        fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_else(|| Self {
                pdf_rel_path: pdf_rel_path.to_string(),
                ..Default::default()
            })
    }

    pub fn delete_sidecar(vault_dir: &Path, pdf_rel_path: &str) -> Result<(), String> {
        let path = Self::sidecar_path(vault_dir, pdf_rel_path);
        if path.is_file() {
            fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_highlights_sticky_notes_and_searches_pages() {
        let dir = tempfile::tempdir().unwrap();
        let mut doc = PdfAnnotationDoc {
            pdf_rel_path: "Papers/Rust.pdf".into(),
            page_count: 2,
            extracted_pages: vec![
                "Ownership guarantees memory safety without GC.".into(),
                "Borrowing allows shared or mutable references.".into(),
            ],
            ..Default::default()
        };
        doc.highlights.push(PdfHighlight {
            id: "h1".into(),
            page_index: 0,
            quote: "memory safety".into(),
            note: "Core invariant".into(),
            color: "#FDE68A".into(),
            rect: [0.1, 0.2, 0.4, 0.05],
            created_at: 100,
        });
        doc.sticky_notes.push(PdfStickyNote {
            id: "s1".into(),
            page_index: 1,
            x: 0.7,
            y: 0.3,
            text: "Re-read chapter 4".into(),
            color: "#BFDBFE".into(),
        });
        doc.save(dir.path()).unwrap();

        let list = PdfAnnotationDoc::list_sidecars(dir.path());
        assert_eq!(list, vec!["Papers/Rust.pdf"]);

        let loaded = PdfAnnotationDoc::load(dir.path(), "Papers/Rust.pdf");
        assert_eq!(loaded.highlights.len(), 1);
        assert_eq!(loaded.sticky_notes.len(), 1);
        let hits = loaded.search_text("borrowing");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].0, 1);
    }
}

//! Content-hashed attachment store inside `<vault>/.meteon/assets/`.
//!
//! Guarantees path-traversal protection, SHA-256 deduplication, and
//! reference-safe deletion so files still linked by any block are never removed.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::editor::{BlockDoc, BlockKind};
use crate::model::{PageId, PageMeta};
use crate::storage::atomic_write_bytes;

pub const ASSETS_REL_DIR: &str = ".meteon/assets";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AttachmentMeta {
    pub id: String,
    pub filename: String,
    pub mime: String,
    pub size_bytes: u64,
    pub sha256: String,
    /// Relative path inside the vault root, e.g. `.meteon/assets/<hash12>-photo.png`.
    pub rel_path: String,
    #[serde(default)]
    pub caption: String,
    #[serde(default)]
    pub alt_text: String,
    pub created_at: i64,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// Strip directory traversal segments and unsafe filename characters.
pub fn sanitize_filename(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("file");
    let mut cleaned = String::new();
    for ch in base.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
            cleaned.push(ch);
        } else if ch == ' ' {
            cleaned.push('_');
        }
    }
    let cleaned = cleaned.trim_matches('.').to_string();
    if cleaned.is_empty() {
        "file.bin".to_string()
    } else {
        cleaned.chars().take(80).collect()
    }
}

pub fn guess_mime(filename: &str) -> &'static str {
    let ext = filename
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "mp4" | "webm" | "mov" => "video/mp4",
        "mp3" | "wav" | "ogg" | "m4a" => "audio/mpeg",
        "txt" | "md" => "text/plain",
        "json" => "application/json",
        _ => "application/octet-stream",
    }
}

fn safe_vault_join(vault_dir: &Path, rel_path: &str) -> io::Result<PathBuf> {
    if rel_path.contains("..") || rel_path.starts_with('/') || rel_path.starts_with('\\') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid attachment path",
        ));
    }
    Ok(vault_dir.join(rel_path))
}

/// Copy attachment bytes into `<vault>/.meteon/assets/` deduplicated by SHA-256.
pub fn store_attachment_bytes(
    vault_dir: &Path,
    existing: &mut Vec<AttachmentMeta>,
    filename: &str,
    bytes: &[u8],
    mime: Option<&str>,
    now: i64,
) -> io::Result<AttachmentMeta> {
    let safe_name = sanitize_filename(filename);
    let hash = sha256_hex(bytes);
    if let Some(found) = existing.iter().find(|a| a.sha256 == hash).cloned() {
        let path = safe_vault_join(vault_dir, &found.rel_path)?;
        if path.is_file() {
            return Ok(found);
        }
        atomic_write_bytes(&path, bytes).map_err(io::Error::other)?;
        return Ok(found);
    }

    let prefix = &hash[..12];
    let rel_path = format!("{ASSETS_REL_DIR}/{prefix}-{safe_name}");
    let full_path = safe_vault_join(vault_dir, &rel_path)?;
    atomic_write_bytes(&full_path, bytes).map_err(io::Error::other)?;

    let meta = AttachmentMeta {
        id: format!("att-{}", Uuid::new_v4()),
        filename: safe_name.clone(),
        mime: mime.unwrap_or_else(|| guess_mime(&safe_name)).to_string(),
        size_bytes: bytes.len() as u64,
        sha256: hash,
        rel_path,
        caption: String::new(),
        alt_text: String::new(),
        created_at: now,
    };
    existing.push(meta.clone());
    Ok(meta)
}

pub fn is_attachment_referenced(
    pages: &[PageMeta],
    docs: &BTreeMap<PageId, BlockDoc>,
    rel_path: &str,
) -> bool {
    if pages
        .iter()
        .any(|p| p.cover.as_deref() == Some(rel_path) || p.profile_matches(rel_path))
    {
        return true;
    }
    docs.values().any(|doc| {
        doc.blocks.iter().any(|b| {
            matches!(
                b.kind,
                BlockKind::Image
                    | BlockKind::Video
                    | BlockKind::Audio
                    | BlockKind::File
                    | BlockKind::Pdf
                    | BlockKind::Bookmark
            ) && (b.target_id.as_deref() == Some(rel_path) || b.text.contains(rel_path))
        })
    })
}

trait PageMetaExt {
    fn profile_matches(&self, _rel_path: &str) -> bool {
        false
    }
}
impl PageMetaExt for PageMeta {}

/// Deletes an attachment from metadata and disk ONLY when no block or cover references it.
pub fn remove_attachment_if_unreferenced(
    vault_dir: &Path,
    attachments: &mut Vec<AttachmentMeta>,
    pages: &[PageMeta],
    docs: &BTreeMap<PageId, BlockDoc>,
    attachment_id: &str,
) -> io::Result<bool> {
    let Some(idx) = attachments.iter().position(|a| a.id == attachment_id) else {
        return Ok(false);
    };
    let rel_path = attachments[idx].rel_path.clone();
    if is_attachment_referenced(pages, docs, &rel_path) {
        return Ok(false);
    }
    let full = safe_vault_join(vault_dir, &rel_path)?;
    if full.is_file() {
        std::fs::remove_file(full)?;
    }
    attachments.remove(idx);
    Ok(true)
}

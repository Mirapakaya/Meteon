use crate::model::{AppPreferences, PageMeta};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use uuid::Uuid;

pub fn validate_relative_path(rel: &str) -> Result<PathBuf, String> {
    if rel.trim().is_empty() || rel.contains('\0') {
        return Err("Invalid empty or null path.".to_string());
    }
    let p = Path::new(rel);
    if p.is_absolute() {
        return Err("Absolute paths are not allowed inside the vault.".to_string());
    }
    let mut clean = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::Normal(c) => clean.push(c),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err("Path traversal is not permitted.".to_string());
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err("Resolved path is empty.".to_string());
    }
    Ok(clean)
}

pub fn atomic_write_bytes(target: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Create dir failed: {e}"))?;
    }
    let tmp_name = format!(
        ".{}.meteon-tmp-{}",
        target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file"),
        Uuid::new_v4()
    );
    let tmp_path = target.with_file_name(tmp_name);
    {
        let mut f = File::create(&tmp_path).map_err(|e| format!("Temp create failed: {e}"))?;
        f.write_all(data)
            .map_err(|e| format!("Write failed: {e}"))?;
        f.sync_all().map_err(|e| format!("Sync failed: {e}"))?;
    }
    fs::rename(&tmp_path, target).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("Atomic rename failed: {e}")
    })
}

pub fn safe_filename(title: &str) -> String {
    let cleaned = title
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '-',
            _ => c,
        })
        .collect::<String>();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "Untitled".to_string()
    } else {
        trimmed.chars().take(100).collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultBackup {
    pub version: u32,
    pub created_at: i64,
    pub preferences: AppPreferences,
    pub files: BTreeMap<String, String>,
}

pub fn build_backup(
    vault_root: &Path,
    preferences: &AppPreferences,
    now: i64,
) -> Result<VaultBackup, String> {
    let mut files = BTreeMap::new();
    collect_text_files(vault_root, vault_root, &mut files)?;
    Ok(VaultBackup {
        version: 1,
        created_at: now,
        preferences: preferences.clone(),
        files,
    })
}

fn collect_text_files(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(|e| format!("Read dir failed: {e}"))? {
        let entry = entry.map_err(|e| format!("Entry error: {e}"))?;
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with(".meteon-tmp-") {
            continue;
        }
        if path.is_dir() {
            collect_text_files(root, &path, out)?;
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str())
            && matches!(ext, "md" | "canvas" | "json")
        {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            if let Ok(text) = fs::read_to_string(&path) {
                out.insert(rel, text);
            }
        }
    }
    Ok(())
}

pub fn restore_backup(vault_root: &Path, backup: &VaultBackup) -> Result<usize, String> {
    let mut restored = 0usize;
    for (rel, content) in &backup.files {
        let safe_rel = validate_relative_path(rel)?;
        let target = vault_root.join(safe_rel);
        atomic_write_bytes(&target, content.as_bytes())?;
        restored += 1;
    }
    Ok(restored)
}

pub fn save_preferences(vault_root: &Path, prefs: &AppPreferences) -> Result<(), String> {
    let path = vault_root.join(".meteon").join("preferences.json");
    let json = serde_json::to_vec_pretty(prefs).map_err(|e| e.to_string())?;
    atomic_write_bytes(&path, &json)
}

pub fn load_preferences(vault_root: &Path) -> AppPreferences {
    let path = vault_root.join(".meteon").join("preferences.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_page_markdown(
    vault_root: &Path,
    meta: &PageMeta,
    body_md: &str,
) -> Result<PathBuf, String> {
    let rel = meta
        .file_path
        .clone()
        .unwrap_or_else(|| format!("{}.md", safe_filename(&meta.title)));
    let safe_rel = validate_relative_path(&rel)?;
    let mut fm = meta.extra_frontmatter.clone();
    fm.insert(
        "meteon_id".into(),
        serde_yaml_ng::Value::String(meta.id.clone()),
    );
    fm.insert(
        "title".into(),
        serde_yaml_ng::Value::String(meta.title.clone()),
    );
    if let Some(icon) = &meta.icon {
        fm.insert("icon".into(), serde_yaml_ng::Value::String(icon.clone()));
    } else {
        fm.remove("icon");
    }
    if !meta.tags.is_empty() {
        fm.insert(
            "tags".into(),
            serde_yaml_ng::Value::Sequence(
                meta.tags
                    .iter()
                    .map(|t| serde_yaml_ng::Value::String(t.clone()))
                    .collect(),
            ),
        );
    } else {
        fm.remove("tags");
    }
    let full = crate::markdown::join_frontmatter(&fm, body_md);
    let target = vault_root.join(safe_rel);
    atomic_write_bytes(&target, full.as_bytes())?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal() {
        assert!(validate_relative_path("../evil.md").is_err());
        assert!(validate_relative_path("/etc/passwd").is_err());
        assert!(validate_relative_path("Notes/ok.md").is_ok());
    }

    #[test]
    fn atomic_backup_and_restore_roundtrip() {
        let src = tempfile::tempdir().unwrap();
        let dst = tempfile::tempdir().unwrap();
        atomic_write_bytes(&src.path().join("Hello.md"), b"# Hello\nWorld").unwrap();
        let prefs = AppPreferences::default();
        let bak = build_backup(src.path(), &prefs, 123).unwrap();
        let count = restore_backup(dst.path(), &bak).unwrap();
        assert_eq!(count, 1);
        assert_eq!(
            fs::read_to_string(dst.path().join("Hello.md")).unwrap(),
            "# Hello\nWorld"
        );
    }
}

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredVault {
    pub path: PathBuf,
    pub name: String,
    pub markdown_count: usize,
    pub canvas_count: usize,
    pub has_legacy_prefs: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationReport {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub backup_dir: PathBuf,
    pub copied_files: usize,
    pub skipped_files: usize,
    pub failed_files: Vec<String>,
    pub checksum_verified: bool,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn count_vault_files(dir: &Path, md: &mut usize, canvas: &mut usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            count_vault_files(&path, md, canvas);
        } else if name.ends_with(".md") {
            *md += 1;
        } else if name.ends_with(".canvas") {
            *canvas += 1;
        }
    }
}

/// Inspect candidate directories for existing Meteon vaults without modifying anything.
pub fn discover_legacy_vaults(candidates: &[PathBuf]) -> Vec<DiscoveredVault> {
    let mut found = Vec::new();
    for path in candidates {
        if !path.is_dir() {
            continue;
        }
        let mut md = 0;
        let mut canvas = 0;
        count_vault_files(path, &mut md, &mut canvas);
        let has_legacy_prefs = path.join(".meteon").join("preferences.json").is_file()
            || path.join("prefs.json").is_file();
        if md > 0 || canvas > 0 || has_legacy_prefs {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Vault".into());
            found.push(DiscoveredVault {
                path: path.clone(),
                name,
                markdown_count: md,
                canvas_count: canvas,
                has_legacy_prefs,
            });
        }
    }
    found
}

fn copy_verified(
    src_root: &Path,
    src_dir: &Path,
    dst_root: &Path,
    backup_root: &Path,
    report: &mut MigrationReport,
) {
    let Ok(entries) = fs::read_dir(src_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let src = entry.path();
        let Ok(rel) = src.strip_prefix(src_root) else {
            report.skipped_files += 1;
            continue;
        };
        if src.is_dir() {
            copy_verified(src_root, &src, dst_root, backup_root, report);
            continue;
        }
        let dst = dst_root.join(rel);
        let bak = backup_root.join(rel);
        match fs::read(&src) {
            Ok(bytes) => {
                let src_hash = sha256_hex(&bytes);
                if let Some(p) = bak.parent() {
                    let _ = fs::create_dir_all(p);
                }
                if let Some(p) = dst.parent() {
                    let _ = fs::create_dir_all(p);
                }
                if let Err(e) = fs::write(&bak, &bytes).and_then(|_| fs::write(&dst, &bytes)) {
                    report
                        .failed_files
                        .push(format!("{}: {e}", rel.to_string_lossy()));
                    report.checksum_verified = false;
                    continue;
                }
                match fs::read(&dst) {
                    Ok(check) if sha256_hex(&check) == src_hash => {
                        report.copied_files += 1;
                    }
                    _ => {
                        report
                            .failed_files
                            .push(format!("{}: checksum mismatch", rel.to_string_lossy()));
                        report.checksum_verified = false;
                    }
                }
            }
            Err(e) => {
                report
                    .failed_files
                    .push(format!("{}: {e}", rel.to_string_lossy()));
                report.checksum_verified = false;
            }
        }
    }
}

/// Non-destructive migration: copies source into a verified backup and destination without deleting source.
pub fn migrate_vault_safe(source: &Path, destination: &Path, backup_dir: &Path) -> MigrationReport {
    let mut report = MigrationReport {
        source: source.to_path_buf(),
        destination: destination.to_path_buf(),
        backup_dir: backup_dir.to_path_buf(),
        copied_files: 0,
        skipped_files: 0,
        failed_files: Vec::new(),
        checksum_verified: true,
    };
    if !source.is_dir() {
        report.checksum_verified = false;
        report
            .failed_files
            .push("Source directory does not exist".into());
        return report;
    }
    copy_verified(source, source, destination, backup_dir, &mut report);
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_and_migrates_without_deleting_source() {
        let src = tempfile::tempdir().unwrap();
        let dst = tempfile::tempdir().unwrap();
        let bak = tempfile::tempdir().unwrap();
        fs::write(src.path().join("Note.md"), "# Note\nBody").unwrap();
        fs::write(src.path().join("Map.canvas"), "{\"nodes\":[],\"edges\":[]}").unwrap();

        let found = discover_legacy_vaults(&[src.path().to_path_buf()]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].markdown_count, 1);
        assert_eq!(found[0].canvas_count, 1);

        let rep = migrate_vault_safe(src.path(), dst.path(), bak.path());
        assert!(rep.checksum_verified);
        assert_eq!(rep.copied_files, 2);
        assert!(rep.failed_files.is_empty());
        assert!(src.path().join("Note.md").is_file());
        assert!(dst.path().join("Note.md").is_file());
        assert!(bak.path().join("Note.md").is_file());
    }
}

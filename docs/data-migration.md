# Data Compatibility & Migration

`crates/meteon-core` preserves Meteon's existing vault conventions:
- Plain `.md` Markdown files with YAML frontmatter (unknown keys are retained verbatim in `PageMeta::extra_frontmatter`).
- Encrypted notes use the exact `meteon-encrypted: aes-256-gcm` header format (`salt`, `iv`, `iterations: 600000`).
- Canvas files use JSON Canvas 1.0 (`nodes`, `edges`).
- `.meteon/preferences.json` and `.meteon/backup-latest.json` store local preferences and verified backups atomically.

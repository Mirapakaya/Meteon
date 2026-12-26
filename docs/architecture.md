# Meteon Android Rust Architecture

- Workspace: Root `meteon` (Tessera 4.0 Android app) + `crates/meteon-core` (pure-Rust domain, storage, encryption, editor, database, search, graph, canvas, flashcards, assistant).
- UI Layer: Pure Rust `#[tessera]` components with `tessera-components 4.1` GPU rendering on Android `GameActivity`.
- Storage: Local Markdown + YAML frontmatter (unknown keys preserved), atomic temp+fsync+rename writes, path-traversal guards, AES-256-GCM + PBKDF2-HMAC-SHA256 encryption.
- Platform Target: Android (`org.phireox.meteon`, `minSdk = 24`, `compileSdk = 35`). No WebView, React, TypeScript, JavaScript, HTML, CSS, or Tauri runtime.

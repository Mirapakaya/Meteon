# Repository Migration Provenance

This standalone repository hosts the native Rust Android implementation of **Meteon**.

| Source | Repository | Branch | Commit SHA |
|---|---|---|---|
| Rust implementation import | `Mirapakaya/Meteon-3.0.0` | `android-rust-rewrite` | `c25cea6dbb1154284e4e022820f6d974bd181bf3` |
| Legacy 3.0.0 reference | `Mirapakaya/Meteon-3.0.0` | `main` | `1f2e81068037259326a0714f95edb37683d8f20c` |

- The legacy repository is preserved intact as [Mirapakaya/Meteon-3.0.0](https://github.com/Mirapakaya/Meteon-3.0.0).
- This repository starts with an independent Git history on default branch `android-rust-rewrite`.
- No legacy web/TypeScript/Tauri code is imported here; desired capabilities are ported cleanly into Rust.
- Android package ID remains `org.phireox.meteon`.

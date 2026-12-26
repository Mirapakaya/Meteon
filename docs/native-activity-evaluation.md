# Android Host Glue Evaluation: `NativeActivity` vs. `GameActivity`

## Current Repository State
Meteon's **application code** (logic, models, storage, editor, databases, canvas, UI, AI client, tests) is **100% Rust** (`crates/` + `src/`).

The generated Android host directory (`gen/android/`) contains **framework-owned Tessera glue files**:
- `gen/android/app/src/main/java/com/tessera/TesseraGameActivity.java`
- `gen/android/app/src/main/java/com/tessera/TesseraPlatformViewFactory.java`

These are generated automatically by `cargo-tessera` and contain zero Meteon business logic. We do **not** hand-author Kotlin or Java application code, and we do **not** embed a WebView.

## Feasibility Evaluation: Pure `NativeActivity` (`android-activity`)

| Requirement | `NativeActivity` (stock NDK) | `GameActivity` (Tessera default) |
|---|---|---|
| Full Unicode / Emoji input | Limited; requires custom JNI IME bridge | Supported via `InputConnection` / `TextInputClient` |
| Indic script shaping & composing input | Poor without full Java `InputConnection` | Supported via Android IME composing ranges |
| IME composing ranges | Not exposed natively | Supported |
| Cursor positioning & text selection | Manual custom overlay only | Integrates with Android `InputConnection` |
| Selection handles / action mode | Must reimplement in Rust or JNI | Compatible with host bridge |
| Copy / paste / clipboard | Requires JNI anyway | Built-in via `tessera_platform` clipboard plugin |
| Dictation / voice IME | Limited | Works through standard Android IME |
| Hardware keyboard | Basic keycodes | Full key + text events |
| Multiline editing & focus restoration | Fragile across rotation | Managed cleanly by `androidx.games:games-activity` |
| Predictive back & edge-to-edge insets | Requires extra JNI glue | Built into `AppCompatActivity` / `GameActivity` |

## Decision
**Retain Tessera's generated `com.tessera.TesseraGameActivity` host.**

Replacing `GameActivity` with `NativeActivity` purely to eliminate two generated Java host files would degrade Unicode/Indic input, IME composition, selection, and keyboard handling for a writing-focused workspace app. We state precisely: **Meteon's application is 100% Rust; `gen/android/` retains Tessera's generated Java host glue.**

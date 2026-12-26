# Meteon 4.0 — Backlog

## Foundation & Build
- [x] Pure Rust + Tessera 4.0 Android app (`org.phireox.meteon`), zero React/TS/WebView/M3 widgets
- [x] All `src/components/` helpers converted to `#[tessera]` (`cargo tessera check` 0 warnings)
- [x] 139 vendored Lucide SVGs + `icon_for_emoji()` fallback
- [x] 8 bundled OFL fonts registered via `tessera_components::fonts::Fonts` (`Inter`, `Source Serif 4`, `JetBrains Mono`)
- [x] `ThemeMode::System` default + safe `system_is_dark()` fallback (`false`)
- [x] Safe `Shape::Ellipse` / `h/2` pill radii, hidden scrollbars, left-aligned section headers
- [x] CI `verify` + `android-apk` + API 35 `lavapipe` `emulator-smoke` green (run `51970098705`)
- [ ] Copy production keystore secrets (`ANDROID_KEYSTORE*`) from `Mirapakaya/Meteon-3.0.0`
- [ ] Live dynamic `uiMode` dark-mode switch refresh without relaunch

## Screens (Visually Verified on Emulator API 35)
- [x] S06 Home (Light) — `docs/visual/s06-home-light.png`
- [x] S07 New menu popover — `docs/visual/s07-new-menu.png`
- [x] S08 Workspace menu popover — `docs/visual/s08-workspace-menu.png`
- [x] S09 Search — `docs/visual/s09-search.png`
- [x] S10 Search filters sheet — `docs/visual/s10-search-filters.png`
- [x] S11 Page editor (Light) — `docs/visual/s11-page.png`
- [x] S20 Page actions sheet (OFL font preview) — `docs/visual/s20-page-actions.png`
- [x] S40 Assistant (off by default) — `docs/visual/s40-assistant.png`
- [x] S43 Inbox — `docs/visual/s43-inbox.png`
- [x] S44 Settings (Light & Dark) — `docs/visual/s44-settings-light.png`, `docs/visual/s44-settings-dark.png`
- [ ] S01 Splash (capture before async Home mount)
- [ ] S02–S05 Onboarding screens
- [ ] S06 Home (Dark) — post-alignment capture
- [ ] S13 Block menu grid (fix emulator tap coordinate)
- [ ] S21–S28 Remaining page sheets (Icon, Cover, Move, Export, History, Comments, Templates)
- [ ] S29–S39 Databases (Table, Board, Calendar, Gallery, Layout picker, View settings, Row peek)
- [ ] S49 Tasks, Calendar, Journal, Canvas, Graph, Flashcards, Files/Archive/Trash, Quick Capture
- [ ] Component Gallery screenshot verification

## Visual Polish & Platform Features
- [ ] Increase `list_row` height when `subtitle` is present (`s43-inbox.png` spacing)
- [ ] Refine `s11-page.png` cover icon placement & `KeyboardToolbar` trailing button padding
- [ ] Unified single-document rich-text editor with selection handles & drag-to-reorder blocks
- [ ] Database filter/sort/property/automation builder UIs
- [ ] Android JNI bridges: SAF file picker, Photo Picker, Keystore, AlarmManager, Share Intent, Widgets
- [ ] `hayro` PDF viewer evaluation
- [ ] Physical Android device testing (gestures, IME, Unicode/Indic, predictive back, rotation)
- [ ] TalkBack / AccessKit accessibility verification

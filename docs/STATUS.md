# Meteon 4.0 — Status

Last verified commit: `b6eb7b2` + `section_header` alignment fix on `android-rust-rewrite`.
CI run: [51970098705](https://github.com/Mirapakaya/Meteon/actions/runs/51970098705) — all 3 jobs passed (`verify`, `android-apk`, `emulator-smoke`).

## Verified Done

- Zero-Material custom `#[tessera]` component kit in `src/components/` (`md3::button`, `icon_button`, `text_field`, `switch`, `checkbox`, `bottom_sheet`, `dialog`, `chip`, `card`, `list_item`, `navigation_drawer`, `material_icons` all removed — 0 matches).
- `cargo tessera check` passes with 0 errors and 0 warnings across 5 crates (`T0001`/`T0002` fully resolved).
- Bundled OFL fonts registered via `tessera_components::fonts::Fonts` (`Inter`, `Source Serif 4`, `JetBrains Mono`) — visibly confirmed in `docs/visual/s20-page-actions.png` (`Default` / `Serif` / `Mono`).
- 139 Lucide SVGs embedded directly (`assets/icons/`) plus `icon_for_emoji()` fallback so cards and rows never render blank glyphs or ellipses.
- Fixed pill/circle SDF rendering (`Shape::Ellipse` and exact `h/2` radii replacing `Dp(999.0)`).
- Hidden default thick scrollbars (`ScrollBarBehavior::Hidden`) and left-aligned `lazy_column` items and `section_header` rows.
- `AppPreferences::default().theme` set to `ThemeMode::System` with `system_is_dark()` fallback `false`.
- All 38 workspace tests pass (including `thousand_page_workspace_persists_reopens_and_searches`).
- Signed ARM64 APK (`debug-signed-alpha`, `17,206,861` bytes, SHA-256 `c06c3621ec06ed95ea98aeb6b28b2d7f6d3584fd9d0456882157019b8f514b35`) published to `v4.0.0-alpha.1`.
- 11 distinct emulator screenshots committed to `docs/visual/` (10 light mode from run `51970098705` + `s44-settings-dark.png` from run `51963523824`).

## Honest Open Gaps / Not Yet Verified

- `s06-home-dark.png`: live `adb shell cmd uimode night yes` did not force an immediate rebuild without app relaunch/interaction, so a post-alignment dark-mode Home screenshot was not committed.
- `s13-block-menu.png`: emulator tap hit the first `KeyboardToolbar` icon (Assistant) instead of `+`, so the block menu grid screenshot is not yet captured/verified.
- Small visual polish found during screenshot review:
  - `s43-inbox.png`: subtitle `"Due today · Tasks"` sits close to the bottom hairline border of its card; increase `list_row` height when `subtitle` is present.
  - `s11-page.png`: cover icon positioning and right-edge `KeyboardToolbar` spacing.
- Capture & visually verify remaining screens on emulator: `S02–S05` onboarding, `S13` block menu, `S29–S39` databases/board/calendar/gallery, `S49` tasks/journal/canvas/graph/flashcards, and Component Gallery.
- Deeper features still pending: unified single-document rich-text selection/IME cursor handles and block drag-to-reorder, table/mention/media/synced blocks, full database filter/sort/property/automation builders, Android JNI bridges (SAF picker, Photo Picker, Android Keystore, AlarmManager, Share Intent, Widgets), `hayro` PDF viewer evaluation, and TalkBack/AccessKit.
- Physical Android phone testing not yet performed.
- Production keystore signing: copy `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`, and `ANDROID_KEY_ALIAS` from `Mirapakaya/Meteon-3.0.0` → `Mirapakaya/Meteon` Settings → Secrets → Actions.

# Meteon 4.0 Status

- **Branch:** `android-rust-rewrite`
- **Latest APK Release:** [`v4.0.0-alpha.6`](https://github.com/Mirapakaya/Meteon/releases/tag/v4.0.0-alpha.6) (`debug-signed-alpha`, `19,381,837` bytes, SHA-256 `2637ae203c57926f1d478a36113507c7ca5539808a82296dfea60bffac33a2e5`)
- **Latest Code Commit:** `c2db14e` (Phase 5 feature commit `19eb48e`, UI/sheet/placeholder fix `c2db14e`)
- **Latest CI Runs:** [`52088116023`](https://github.com/Mirapakaya/Meteon/actions/runs/52088116023) (all 3 jobs green, APK published) · [`52091432054`](https://github.com/Mirapakaya/Meteon/actions/runs/52091432054) (`skip_apk=true`, Tasks/Task detail/Calendar agenda captures)
- **Emulator Crash Log:** `0` bytes (`emulator-crash.txt` across both API 35 runs)

## Completed Phases

- **Tasks, Calendar, Native Reminders, Inbox, Journal & Templates (Phase 5):**
  - **Core (`meteon-core`):** task priority/repeat/filter/sort (`Open`, `Today`, `Overdue`, `Done`, `All`), subtask CRUD, `depends_on` cleanup on delete, deduplicated overdue/today Inbox sync, unified `CalendarAgenda` (tasks + journal entries + dated database rows), and custom template round-trips (`Tested` — `phase5_productivity.rs`, 4/4).
  - **Android Native Reminders (`ReminderBridge.java`, `ReminderReceiver.java`, `AndroidManifest.xml`, `proguard-rules.pro`):** `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED`, `SCHEDULE_EXACT_ALARM`, `NotificationChannel("meteon_reminders")`, `SharedPreferences` persistence, `AlarmManager.setExactAndAllowWhileIdle` with `setAndAllowWhileIdle` fallback, `BOOT_COMPLETED` / `MY_PACKAGE_REPLACED` reschedule receiver, ProGuard `-keep` rules, JNI `load_app_class` + 2-second cached permission query + UI-thread permission prompt (`Verified on emulator` registration via `dumpsys package org.phireox.meteon`; real device reboot firing **Not verified on phone**).
  - **UI & Global Polish:** Tasks screen w/ filters, scrollable Task Detail sheet (`Priority`, `Due date` presets, `Repeat`, `AlarmManager` presets, subtasks, delete confirmation), unified Calendar day agenda (`Journal`, `+ Task`), Inbox runtime notification permission banner + `New local reminder` bottom sheet + Read/Open/Archive/Delete actions, Journal search & empty state, Templates description search & custom template CRUD. Elevated Inbox & Task sheets into full-screen overlays above top pills and floating dock, added visible muted placeholders to `clean_input` and `bare_input` app-wide, and increased bottom sheet clearance (`Verified on emulator` except `Templates` screenshot).
- **Databases (Phase 4):** all 19 property types, 22 rollup ops, 11 views, formulas, relations, automations, offline place parser, CSV export, and 1,000-row scaling (`Tested` & core views `Verified on emulator`).
- **Workspace Core & Navigation (Phase 3):** clean empty default titles, Trash & Restore + `am force-stop` persistence, recursive cycle-safe tree, Recents, favorite reorder, privacy-safe search, Comments/History, Workspaces CRUD (`Tested` & core flow `Verified on emulator`).
- **Full Block Editor & Attachments (Phase 2):** 34 block types, shortcuts & inline triggers, synced blocks, backlinks, Format & Color, Block actions, per-page options, IME, content-hashed attachments (`Tested` & core sheets `Verified on emulator`).
- **Foundation & Safety (Phase 1):** command layer, undo history, debounced `SaveWorker`, `.meteon/journal.json`, corrupt `workspace.json` backup guard, secrets separation, clean onboarding (`Tested` & `Verified on emulator`).

## Verification Matrix

- Host checks (`cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` **66/66**): **Tested**.
- `crates/meteon-core/tests/phase5_productivity.rs` (4/4): **Tested**.
- `dumpsys package org.phireox.meteon` (`emulator-alarm-receiver.txt`): `org.phireox.meteon/.ReminderReceiver` registered for `BOOT_COMPLETED`, `ACTION_FIRE_REMINDER`, and `MY_PACKAGE_REPLACED` in release-minified build: **Verified on emulator**.
- API 35 emulator screenshots (`v4.0.0-alpha.6`, `c2db14e`): `p5-01-tasks.png`, `p5-02-task-detail.png`, `p5-03-calendar-agenda.png`, `p5-04-inbox-reminder.png`, `p5-05-journal.png`, `s43-inbox.png`, `s02-create-profile.png`: **Verified on emulator**.

## Still Broken / Open Gaps

- **Templates screenshot not yet captured:** `y=1768` in CI run `52091432054` opened `Files` instead of `Templates` (`Templates` sits at `y=1915` in `p5-00-tools-bottom.png`); core template catalog/custom CRUD is **Tested**, capture `Templates` in Phase 6's emulator run.
- **Physical device verification pending:** real Android phone reboot firing for `AlarmManager` + `BOOT_COMPLETED` reminders, exact-alarm toggle behavior on Android 14+, and notification shade rendering with `R.mipmap.ic_launcher` are **Not verified on phone**.
- **Soft keyboard & bottom dock on `Journal`:** when the keyboard opens on `Journal`, the Home floating dock rides above the keyboard (`emu_phase5_v2` `p5-03`). Hide dock while a text input is focused in a follow-up polish pass.
- **Status bar inset flake on `lavapipe` run `52091432054`:** the top clock line sat ~2px clipped in `emu_phase5_v4` (did not occur in `emu_phase5_v2`). Verify edge-to-edge top inset on a real device.
- **Back-press double-pop investigation:** Android `keyevent 4` jumped from `row_detail_sheet` straight to `Home` in Phase 4 CI; scrim dismissal works cleanly.
- **Phase 4 database UI gaps:** inline `Rollup`/`Button`/`Number format` pickers, `Board` drag-and-drop, horizontal scroll for 4+ `Table` columns, and emulator captures for secondary DB views (`Timeline`, `Chart`, `Dashboard`, `Map`, `Feed`, `List`, `Form`).
- **Remaining phases (6–9):** canvas/mind map/graph/flashcards/tags/PDF, import/export/backup/encryption UI, assistant streaming/mock-server, languages/TalkBack/widgets/sync.
- **Production signing:** copy `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`, and `ANDROID_KEY_ALIAS` from `Mirapakaya/Meteon-3.0.0` → `Mirapakaya/Meteon` Settings → Secrets → Actions (`debug-signed-alpha` until set).

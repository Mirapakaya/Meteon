# Reference Visual Audit

Source collection: `~/storage/downloads/update/meteon-notion-ui/` (**634 `.webp` frames**: 625 numbered mobile frames + 9 web preview frames).

> **Honesty notice:** Only the **29 representative frames** listed below have been directly opened and visually inspected so far. The remaining **605 frames** remain marked `metadata_only` in `docs/reference-frame-map.csv` until visually reviewed.

## Visually Inspected Frames (29 / 634)

| Frame | Resolution | Observed Screen & Layout | Decision | Target Meteon Screen |
|---|---|---|---|---|
| `0014-4dca9715fc8f.webp` | 1179x2556 | Light Home: top pill bar (`[A] [Home] [Chat] [Calendar] [Inbox]`), promo card (meeting notes — **exclude**), `Private ⌄ ...` page list, floating bottom dock (`[Search] [Ask AI] [New page]`). | Adapt (exclude meeting promo) | `Home`, `Shell` |
| `0070-48d1c4564b67.webp` | 1179x2556 | Light Home with horizontal `Recents ⌄` cards (gray upper band, icon, white lower title band) above `Private ⌄` list and floating bottom dock. | Recreate | `Home` |
| `0110-3ee606701335.webp` | 1179x2556 | `Move to` bottom sheet: centered drag handle, `Move to` title, blue `Done` button, rounded search input, grouped `Suggested` rows with hairline dividers; `Teamspaces` section (**exclude**). | Recreate (local tree only) | `MoveToSheet` |
| `0160-d425e1722755.webp` | 1179x2556 | Page editor with soft keyboard open: `<` back, centered `Private >` pill, export/share & `...`, bold H1 title, bullet list, slim action toolbar docked directly above keyboard (`[block] [image] [@] ... [hide kb]`). | Recreate | `PageEditor` |
| `0190-ee232304e37d.webp` | 1179x2556 | `Link` bottom sheet: drag handle, centered `Link`, blue `Cancel`, rounded input with clear `×`, live suggestion row below. | Recreate | `LinkSheet` |
| `0220-caa6203f1032.webp` | 1179x2556 | `Basic blocks` 2-column insertion sheet below active `+` floating toolbar (`Text`, `Heading 1–4`, `Bulleted list`, `Numbered list`, `To-do list`, `Toggle list`, `Page`). | Recreate | `SlashSheet` |
| `0250-75fa267f7bdc.webp` | 1179x2556 | Inline database `Table` inside page: compact toolbar (`[Table ⌄]` pill, search, filter, sort, blue split `+ ⌄` button), hairline table grid (`Aa Title`, `Column 1`, `Column 2`, `+`), row `OPEN` chip, `+ New page` footer. | Recreate | `DatabasesScreen` |
| `0300-f287bc5c5695.webp` | 1179x2556 | Inline database summary/count view: `Need to do ⌄` pill, toolbar icons, blue split `+ ⌄`, large centered `Count all` / `3` KPI readout. | Recreate | `DatabasesScreen` (Dashboard) |
| `0450-10de09e76e7f.webp` | 1179x2556 | `File` bottom sheet: `File` header + blue `Close`, segmented `Upload | Link` underline tabs, grouped blue `Choose a file` row. | Recreate (local SAF) | `FilesScreen` / `AttachSheet` |
| `0500-6ec69f5f8f92.webp` | 1179x2556 | Page `Actions` bottom sheet: 3-up font picker (`Ag Default | Ag Serif | Ag Mono`), grouped action list (Favorite, Export, Copy link, Copy contents, Duplicate, Move to, red Move to Trash), offline toggle, second card (Add icon, Add cover, Add comment, View breadcrumb, Customize page). | Recreate (local actions) | `PageActionsSheet` |
| `0540-e6330373e830.webp` | 1179x2556 | Home `Private ⌄` floating sort popover (`Sort by`: `Manual`, `Last edited` with checkmark). | Recreate | `Home` |
| `0580-7c55632b9334.webp` | 1179x2556 | Settings → `Notifications`: `< Settings` header, large title, rows with bold label + muted description + right pill switch (exclude email/Slack digests; keep local reminders). | Recreate (local only) | `SettingsScreen` |
| `0600-34dd7dcba56a.webp` | 1179x2556 | Dark-mode full-screen Assistant modal: circular top-left History icon, centered assistant/model pill, top-right New Chat icon, rounded bottom input (`Ask, search, or make anything...`). | Adapt (optional consent-gated AI) | `AssistantSheet` |
| `web-0869948b-9c33-46d0-ba4a-c5d756bba86b.webp` | 1179x2556 | Page with colored cover banner, `Change cover` pill, overlapping icon, mono font title & lines, `Add comment` link, floating bottom snackbar (`Moved to ... Undo`). | Recreate | `PageView` |

| `0030-32dc72e92d9c.webp` | 1179x2556 | Assistant chat: user bubble, collapsible `2 steps ⌄` trace, underlined page-link chip, copy/feedback/retry row. | Adapt (optional consent AI) | `AssistantSheet` |
| `0050-965f564b13d2.webp` | 1179x2556 | Assistant voice waveform composer bar (`×`, waveform, blue send ↑). | Adapt (optional; text first) | `AssistantSheet` |
| `0090-d80e941a2c6a.webp` | 1179x2556 | `Date` bottom sheet: start/end pills (active blue outline), Sunday-first calendar grid with blue range, `End date` & `Include time` switches, `Date format >`, `Remind >`, `Clear`. | Recreate | `DateSheet` / `Calendar` |
| `0130-ef20e868111f.webp` | 1179x2556 | `Share settings` (`Share | Publish`, invite email, Guest access). | **Exclude** (online sharing) | N/A (excluded) |
| `0175-b7114b6f6205.webp` | 1179x2556 | Page with embedded child page links (`New page`, `Weekly Plan`) and floating bottom dock. | Recreate | `PageView` |
| `0205-ce7ead6f4f1b.webp` | 1179x2556 | `Reaction` / Emoji picker sheet: search box, `Recent`, scrollable grid, bottom category icon bar. | Recreate (page icon/emoji) | `EmojiSheet` |
| `0235-03a58c86bdc3.webp` | 1179x2556 | Inline simple 3×3 editable table block inside page with hairline borders. | Recreate | `PageEditor` |
| `0275-d2ae1cc445d9.webp` | 1179x2556 | 3-col Database `Layout` picker sheet (10 layout tiles with blue selected border) + switches (`Show data source title`, `Show page icon`, `Show timeline by`, `Open pages in`, `Load limit`). | Recreate | `DatabasesScreen` |
| `0340-4c92594479e4.webp` | 1179x2556 | Automation config sheet (`Triggers`, `Sources`, `Settings`; credits/web publish excluded). | Adapt (local rules only) | `DatabasesScreen` |
| `0390-d1cebc62d22e.webp` | 1179x2556 | External `Connections` sheet (Google Drive, GitHub PRs, Figma, Zendesk). | **Exclude** (cloud services) | N/A (excluded) |
| `0420-5b2a93d14e66.webp` | 1179x2556 | Database template recurrence sheet (`Day`, `Weekday`, `Week`, `2 Weeks`, `Month`, `3 Months`, `6 Months`, `Year`). | Recreate | `Tasks` / `DatabasesScreen` |
| `0475-6807019b7cb4.webp` | 1179x2556 | Page with interactive `Shortcut` button block + gear settings icon. | Recreate | `PageEditor` |
| `0520-e53142e39cf6.webp` | 1179x2556 | Page with photo cover banner, overlapping emoji icon, inline comment thread header & reactions. | Recreate (local comments) | `PageView` |
| `0565-ff6cf1fe91bc.webp` | 1179x2556 | SSO/Google/Apple/Microsoft/Passkey/Email sign-in & verification code. | **Exclude** (no auth/accounts) | N/A (excluded) |
| `0615-4c7515cba6bc.webp` | 1179x2556 | Dark-mode Settings `Danger zone` (`Delete workspace` / `Delete my account` modal). | **Exclude** online account; keep local vault delete confirmation | `VaultManager` |

## Remaining Work
- 605 frames remain `metadata_only` in `docs/reference-frame-map.csv` and need visual inspection before claiming complete frame-level parity.
- No automated visual screenshot regression against a running Android emulator/device has been performed yet.

# Reference Interface Audit

Structured inventory of the local reference screenshot archive (`download/update/meteon-notion-ui/`) mapped against **Meteon 2.9.0 → 3.0.0**.

## 1. Archive Summary

| Metric | Value |
|---|---|
| Total `.webp` files on disk | **634** |
| Mobile capture frames (`0000`–`0624`) | **625** |
| Web / preview captures (`web-*.webp`) | **9** |
| Total archive size | **43.98 MB** |
| Resolution `1179 × 2556` | 607 frames |
| Resolution `1180 × 2556` | 18 frames |
| Resolution `1080 × 2460` | 4 frames |
| Resolution `1179 × 2676` | 2 frames |
| Resolution `1125 × 2556` | 2 frames |
| Resolution `1440 × 1020` | 1 frame |

> **Honesty note:** Individual key frames were directly inspected visually (`0014–0016`, `0019`, `0022`, `0025`, `0029`, `0031`, `0033`, `0036`, `0038`, `0040`, `0042–0043`, `0045`, `0050`, `0060`, `0070`, `0080`, `0100`, `0110`, `0120`, `0130`, `0140`, `0150`, `0160`, `0170`, `0190`, `0200`, `0210`, `0220`, `0230`, `0240`, `0250`, `0260`, `0270`, `0280`, `0300`, `0310`, `0320`, `0340`, `0350`, `0360`, `0380`, `0400`, `0420`, `0440`, `0450`, `0460`, `0480`, `0500`, `0520`, `0530`, `0540`, `0550`, `0555`, `0560`, `0570`, `0575`, `0580`, `0590`, `0600`, `0605`, `0610`, `0615`, `0620`, `0624`, plus `web-3777cc84`, `web-85a7efd9`, `web-a50720d0`). Dimensions and counts cover all 634 files on disk. Ranges between sampled frames were inferred conservatively and are never claimed as individually pixel-measured.

## 2. Visual & Interaction Measurements (Adopted Design Tokens)

| Token / Element | Light | Dark | Notes |
|---|---|---|---|
| Main page background | `#FFFFFF` | `#191919` | Quiet, flat, content-first |
| Sidebar / sheet backdrop | `#F7F7F5` | `#202020` | Warm neutral light / deep charcoal dark |
| Secondary surface / grouped card | `#F1F1EF` | `#252525` | Soft hairline containers inside sheets |
| Elevated popover / sheet | `#FFFFFF` | `#2A2A2A` | Natural soft shadow, `14–20px` radius |
| Primary text | `#37352F` | `#E6E6E4` | High contrast body ink |
| Muted text | `#787774` | `#A3A3A0` | Metadata, timestamps, secondary hints |
| Borders | `#E9E9E7` | `#303030` | Hairline separators |
| Primary accent link / action | `#2383E2` | `#529CCA` | Toggles, primary sheet actions, focus rings |
| Motion easing | `cubic-bezier(0.2, 0, 0, 1)` | — | Respects `prefers-reduced-motion: reduce` |
| Icon stroke width | `1.75` (`lucide-react`) | — | 14/16/20/24px tokens |
| Breakpoints | Phone `<700px`, Tablet `700–1099px`, Desktop `≥1100px` | — | Shared CSS + TS constants |

### Observed Mobile Shell Patterns
- **Top Pill Navigation (`0070`, `0540`, `0555`):** `[Avatar pill] [Active expanding pill] [Circular icon pills…] [Settings gear]`.
- **Bottom Floating Dock (`0070`, `0230`, `0250`, `0555`):** `[Search circle] [Ask Assistant pill] [New page circle]`. Hidden when keyboard is open, during search, or inside tablet split view.
- **Sheets (`0045`, `0110`, `0270`, `0310`, `0380`, `0500`, `web-a50720d0`):** Top radius `20px`, centered `36×4px` drag handle, centered title, grouped card rows (`14px` radius, hairline dividers), blue action labels (`Done`/`Cancel`).
- **Inline Block Insert & Formatting (`0220`):** Floating toolbar above keyboard + 2-column `"Basic blocks"` grid sheet for fast thumb insertion.
- **Inline Database Views (`0250`, `0260`, `0320`, `0400`):** Pill view switcher (`Table ▾`), compact Filter/Sort/Settings icons, primary `+` button, soft-tinted semantic status chips with leading dots.
- **Confirmation Modals (`0530`):** Centered rounded card, crisp warning summary, prominent destructive button stacked above Cancel.
- **Comments & Discussion (`0210`, `web-3777cc84`, `web-85a7efd9`):** Local segmented `Open / Resolved` filter, avatar-led entries, quoted context bar.

## 3. Workflow Range Inventory & Meteon Mapping

| Range | Workflow / Area | Action | Meteon Target |
|---|---|---|---|
| `0000–0013` | Splash, login, sign-up | **Exclude** | Local-first startup, zero accounts |
| `0014–0069` | Assistant chat, model picker, prompt settings | **Adopt (optional)** | `AssistantPanel`, `ModelPicker`, `AssistantSettings` (off by default) |
| `0070–0109` | Mobile Home, Recents strip, page list | **Adopt** | `Home.tsx`, `MobileTopPills.tsx`, `RecentCard` |
| `0110–0139` | Move-to sheet, page tree picker | **Adopt** | `Dialogs.tsx` Move dialog, `Sheet.tsx` |
| `0140–0159` | Cloud share, public publish, web indexing | **Exclude** | Keep local export/backup only |
| `0160–0189` | Templates browser & previews | **Adopt (offline)** | `TemplatesView.tsx` + built-in offline templates (no prices/links) |
| `0190–0219` | Link sheet, inline comments / discussion | **Adopt (local)** | `EditorMenus.tsx`, `CommentLayer.tsx` |
| `0220–0249` | Mobile block toolbar & 2-col Basic blocks grid | **Adopt** | `MobileBlockToolbar.tsx` |
| `0250–0449` | Databases: Table, Filter, Sort, Group, Properties, Status pills, Automations, Color rules | **Adopt** | `src/app/components/database/*` (exclude credit usage in `0350–0360`) |
| `0450–0499` | Local file upload/embed sheet | **Adopt (local)** | `FilesView.tsx`, `Media.ts` |
| `0500–0539` | Page Actions sheet, font style pills, History & Restore confirm | **Adopt** | `pageMenu.ts`, `HistoryDialog.tsx`, `PageView.tsx` |
| `0540–0559` | Home sort, Inbox & notification popover | **Adopt (local)** | `NotificationsView.tsx` (`Mark all as read` / `Archive all`) |
| `0560–0579` | Vaults/accounts switcher, paid plans, purchase modal | **Partial** | Keep local Vault switcher; **exclude** accounts, plans, checkout |
| `0580–0599` | Settings, notification prefs, passkeys/cloud login | **Partial** | Keep Appearance/Editor/Notifications/Local Profile/Privacy; **exclude** SSO/passkey/cloud |
| `0600–0624` | Dark assistant, offline pages empty state, delete account/login | **Partial** | Keep dark assistant & offline-first UX; **exclude** account deletion/SSO |

## 4. Strict Exclusions Enforced

None of the following exist or will be introduced in Meteon:
- Login, signup, SSO, passkeys, authentication, account registration, delete account
- Subscriptions, paid plans, pricing, upgrade prompts, credit usage, paywalls, restore purchase
- Meeting creation, scheduling, transcription, recording, team meetings
- Teamspaces, remote collaboration, public publishing, web indexing, remote marketplaces
- Ads, analytics, usage tracking, automatic background uploads

Local calendar views, database calendar views, local reminders, local notifications, and optional user-configured AI remain fully supported.

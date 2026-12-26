#![allow(dead_code)]
//! Vendored Lucide line icons (ISC) and Meteon brand mark.
//! Embedded directly so icons render on frame 0 with zero missing-asset failures.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SvgBytes(pub &'static [u8]);

impl From<&'static [u8]> for SvgBytes {
    fn from(value: &'static [u8]) -> Self {
        Self(value)
    }
}

pub const METEON_MARK: &[u8] = include_bytes!("../../assets/brand/meteon-mark.svg");

pub const ALERT_TRIANGLE: &[u8] = include_bytes!("../../assets/icons/alert-triangle.svg");
pub const ARCHIVE: &[u8] = include_bytes!("../../assets/icons/archive.svg");
pub const ARROW_DOWN: &[u8] = include_bytes!("../../assets/icons/arrow-down.svg");
pub const ARROW_LEFT_RIGHT: &[u8] = include_bytes!("../../assets/icons/arrow-left-right.svg");
pub const ARROW_LEFT: &[u8] = include_bytes!("../../assets/icons/arrow-left.svg");
pub const ARROW_UP_DOWN: &[u8] = include_bytes!("../../assets/icons/arrow-up-down.svg");
pub const ARROW_UP_RIGHT: &[u8] = include_bytes!("../../assets/icons/arrow-up-right.svg");
pub const ARROW_UP: &[u8] = include_bytes!("../../assets/icons/arrow-up.svg");
pub const AT_SIGN: &[u8] = include_bytes!("../../assets/icons/at-sign.svg");
pub const BAR_CHART_3: &[u8] = include_bytes!("../../assets/icons/bar-chart-3.svg");
pub const BELL_OFF: &[u8] = include_bytes!("../../assets/icons/bell-off.svg");
pub const BELL: &[u8] = include_bytes!("../../assets/icons/bell.svg");
pub const BOLD: &[u8] = include_bytes!("../../assets/icons/bold.svg");
pub const BOOK_OPEN: &[u8] = include_bytes!("../../assets/icons/book-open.svg");
pub const BOOKMARK: &[u8] = include_bytes!("../../assets/icons/bookmark.svg");
pub const BRIEFCASE: &[u8] = include_bytes!("../../assets/icons/briefcase.svg");
pub const BUILDING_2: &[u8] = include_bytes!("../../assets/icons/building-2.svg");
pub const CALENDAR: &[u8] = include_bytes!("../../assets/icons/calendar.svg");
pub const CAMERA: &[u8] = include_bytes!("../../assets/icons/camera.svg");
pub const CHECK_SQUARE: &[u8] = include_bytes!("../../assets/icons/check-square.svg");
pub const CHECK: &[u8] = include_bytes!("../../assets/icons/check.svg");
pub const CHEVRON_DOWN: &[u8] = include_bytes!("../../assets/icons/chevron-down.svg");
pub const CHEVRON_LEFT: &[u8] = include_bytes!("../../assets/icons/chevron-left.svg");
pub const CHEVRON_RIGHT: &[u8] = include_bytes!("../../assets/icons/chevron-right.svg");
pub const CHEVRON_UP: &[u8] = include_bytes!("../../assets/icons/chevron-up.svg");
pub const CLOCK: &[u8] = include_bytes!("../../assets/icons/clock.svg");
pub const CODE_2: &[u8] = include_bytes!("../../assets/icons/code-2.svg");
pub const CODE: &[u8] = include_bytes!("../../assets/icons/code.svg");
pub const COLUMNS_2: &[u8] = include_bytes!("../../assets/icons/columns-2.svg");
pub const COLUMNS_3: &[u8] = include_bytes!("../../assets/icons/columns-3.svg");
pub const COPY: &[u8] = include_bytes!("../../assets/icons/copy.svg");
pub const DATABASE: &[u8] = include_bytes!("../../assets/icons/database.svg");
pub const DOWNLOAD: &[u8] = include_bytes!("../../assets/icons/download.svg");
pub const EDIT_3: &[u8] = include_bytes!("../../assets/icons/edit-3.svg");
pub const EXTERNAL_LINK: &[u8] = include_bytes!("../../assets/icons/external-link.svg");
pub const EYE_OFF: &[u8] = include_bytes!("../../assets/icons/eye-off.svg");
pub const EYE: &[u8] = include_bytes!("../../assets/icons/eye.svg");
pub const FILE_TEXT: &[u8] = include_bytes!("../../assets/icons/file-text.svg");
pub const FILE: &[u8] = include_bytes!("../../assets/icons/file.svg");
pub const FILTER: &[u8] = include_bytes!("../../assets/icons/filter.svg");
pub const FOLDER_OPEN: &[u8] = include_bytes!("../../assets/icons/folder-open.svg");
pub const FOLDER: &[u8] = include_bytes!("../../assets/icons/folder.svg");
pub const GIT_BRANCH: &[u8] = include_bytes!("../../assets/icons/git-branch.svg");
pub const GLOBE: &[u8] = include_bytes!("../../assets/icons/globe.svg");
pub const GRADUATION_CAP: &[u8] = include_bytes!("../../assets/icons/graduation-cap.svg");
pub const GRIP_VERTICAL: &[u8] = include_bytes!("../../assets/icons/grip-vertical.svg");
pub const HASH: &[u8] = include_bytes!("../../assets/icons/hash.svg");
pub const HEADING_1: &[u8] = include_bytes!("../../assets/icons/heading-1.svg");
pub const HEADING_2: &[u8] = include_bytes!("../../assets/icons/heading-2.svg");
pub const HEADING_3: &[u8] = include_bytes!("../../assets/icons/heading-3.svg");
pub const HEADING_4: &[u8] = include_bytes!("../../assets/icons/heading-4.svg");
pub const HEART: &[u8] = include_bytes!("../../assets/icons/heart.svg");
pub const HELP_CIRCLE: &[u8] = include_bytes!("../../assets/icons/help-circle.svg");
pub const HIGHLIGHTER: &[u8] = include_bytes!("../../assets/icons/highlighter.svg");
pub const HOME: &[u8] = include_bytes!("../../assets/icons/home.svg");
pub const IMAGE: &[u8] = include_bytes!("../../assets/icons/image.svg");
pub const INBOX: &[u8] = include_bytes!("../../assets/icons/inbox.svg");
pub const INDENT_DECREASE: &[u8] = include_bytes!("../../assets/icons/indent-decrease.svg");
pub const INDENT_INCREASE: &[u8] = include_bytes!("../../assets/icons/indent-increase.svg");
pub const INFO: &[u8] = include_bytes!("../../assets/icons/info.svg");
pub const ITALIC: &[u8] = include_bytes!("../../assets/icons/italic.svg");
pub const KANBAN: &[u8] = include_bytes!("../../assets/icons/kanban.svg");
pub const KEYBOARD_OFF: &[u8] = include_bytes!("../../assets/icons/keyboard-off.svg");
pub const LANGUAGES: &[u8] = include_bytes!("../../assets/icons/languages.svg");
pub const LAYERS: &[u8] = include_bytes!("../../assets/icons/layers.svg");
pub const LAYOUT_GRID: &[u8] = include_bytes!("../../assets/icons/layout-grid.svg");
pub const LAYOUT_LIST: &[u8] = include_bytes!("../../assets/icons/layout-list.svg");
pub const LINE_CHART: &[u8] = include_bytes!("../../assets/icons/line-chart.svg");
pub const LINK: &[u8] = include_bytes!("../../assets/icons/link.svg");
pub const LIST_CHECKS: &[u8] = include_bytes!("../../assets/icons/list-checks.svg");
pub const LIST_ORDERED: &[u8] = include_bytes!("../../assets/icons/list-ordered.svg");
pub const LIST_TODO: &[u8] = include_bytes!("../../assets/icons/list-todo.svg");
pub const LIST_TREE: &[u8] = include_bytes!("../../assets/icons/list-tree.svg");
pub const LIST: &[u8] = include_bytes!("../../assets/icons/list.svg");
pub const LOCK: &[u8] = include_bytes!("../../assets/icons/lock.svg");
pub const MAP_PIN: &[u8] = include_bytes!("../../assets/icons/map-pin.svg");
pub const MAP: &[u8] = include_bytes!("../../assets/icons/map.svg");
pub const MAXIMIZE_2: &[u8] = include_bytes!("../../assets/icons/maximize-2.svg");
pub const MESSAGE_CIRCLE: &[u8] = include_bytes!("../../assets/icons/message-circle.svg");
pub const MIC: &[u8] = include_bytes!("../../assets/icons/mic.svg");
pub const MINIMIZE_2: &[u8] = include_bytes!("../../assets/icons/minimize-2.svg");
pub const MINUS_CIRCLE: &[u8] = include_bytes!("../../assets/icons/minus-circle.svg");
pub const MONITOR: &[u8] = include_bytes!("../../assets/icons/monitor.svg");
pub const MOON: &[u8] = include_bytes!("../../assets/icons/moon.svg");
pub const MORE_HORIZONTAL: &[u8] = include_bytes!("../../assets/icons/more-horizontal.svg");
pub const MOVE_DOWN: &[u8] = include_bytes!("../../assets/icons/move-down.svg");
pub const MOVE_UP: &[u8] = include_bytes!("../../assets/icons/move-up.svg");
pub const MUSIC: &[u8] = include_bytes!("../../assets/icons/music.svg");
pub const NETWORK: &[u8] = include_bytes!("../../assets/icons/network.svg");
pub const PALETTE: &[u8] = include_bytes!("../../assets/icons/palette.svg");
pub const PAPERCLIP: &[u8] = include_bytes!("../../assets/icons/paperclip.svg");
pub const PAUSE: &[u8] = include_bytes!("../../assets/icons/pause.svg");
pub const PENCIL: &[u8] = include_bytes!("../../assets/icons/pencil.svg");
pub const PIE_CHART: &[u8] = include_bytes!("../../assets/icons/pie-chart.svg");
pub const PIN_OFF: &[u8] = include_bytes!("../../assets/icons/pin-off.svg");
pub const PIN: &[u8] = include_bytes!("../../assets/icons/pin.svg");
pub const PLAY: &[u8] = include_bytes!("../../assets/icons/play.svg");
pub const PLUS_CIRCLE: &[u8] = include_bytes!("../../assets/icons/plus-circle.svg");
pub const PLUS: &[u8] = include_bytes!("../../assets/icons/plus.svg");
pub const REDO_2: &[u8] = include_bytes!("../../assets/icons/redo-2.svg");
pub const REFRESH_CW: &[u8] = include_bytes!("../../assets/icons/refresh-cw.svg");
pub const REPEAT: &[u8] = include_bytes!("../../assets/icons/repeat.svg");
pub const ROTATE_CCW: &[u8] = include_bytes!("../../assets/icons/rotate-ccw.svg");
pub const ROTATE_CW: &[u8] = include_bytes!("../../assets/icons/rotate-cw.svg");
pub const SCAN_TEXT: &[u8] = include_bytes!("../../assets/icons/scan-text.svg");
pub const SEARCH: &[u8] = include_bytes!("../../assets/icons/search.svg");
pub const SEND: &[u8] = include_bytes!("../../assets/icons/send.svg");
pub const SETTINGS: &[u8] = include_bytes!("../../assets/icons/settings.svg");
pub const SHARE_2: &[u8] = include_bytes!("../../assets/icons/share-2.svg");
pub const SHARE: &[u8] = include_bytes!("../../assets/icons/share.svg");
pub const SHIELD: &[u8] = include_bytes!("../../assets/icons/shield.svg");
pub const SIGMA: &[u8] = include_bytes!("../../assets/icons/sigma.svg");
pub const SKIP_BACK: &[u8] = include_bytes!("../../assets/icons/skip-back.svg");
pub const SKIP_FORWARD: &[u8] = include_bytes!("../../assets/icons/skip-forward.svg");
pub const SLIDERS_HORIZONTAL: &[u8] = include_bytes!("../../assets/icons/sliders-horizontal.svg");
pub const SMILE: &[u8] = include_bytes!("../../assets/icons/smile.svg");
pub const SPARKLES: &[u8] = include_bytes!("../../assets/icons/sparkles.svg");
pub const SQUARE_PEN: &[u8] = include_bytes!("../../assets/icons/square-pen.svg");
pub const STAR: &[u8] = include_bytes!("../../assets/icons/star.svg");
pub const STRIKETHROUGH: &[u8] = include_bytes!("../../assets/icons/strikethrough.svg");
pub const SUN: &[u8] = include_bytes!("../../assets/icons/sun.svg");
pub const TABLE_2: &[u8] = include_bytes!("../../assets/icons/table-2.svg");
pub const TABLE: &[u8] = include_bytes!("../../assets/icons/table.svg");
pub const TAG: &[u8] = include_bytes!("../../assets/icons/tag.svg");
pub const TAGS: &[u8] = include_bytes!("../../assets/icons/tags.svg");
pub const TEXT_QUOTE: &[u8] = include_bytes!("../../assets/icons/text-quote.svg");
pub const TRASH_2: &[u8] = include_bytes!("../../assets/icons/trash-2.svg");
pub const TYPE_ICON: &[u8] = include_bytes!("../../assets/icons/type.svg");
pub const UNDERLINE: &[u8] = include_bytes!("../../assets/icons/underline.svg");
pub const UNDO_2: &[u8] = include_bytes!("../../assets/icons/undo-2.svg");
pub const UNLOCK: &[u8] = include_bytes!("../../assets/icons/unlock.svg");
pub const UPLOAD: &[u8] = include_bytes!("../../assets/icons/upload.svg");
pub const USER: &[u8] = include_bytes!("../../assets/icons/user.svg");
pub const USERS: &[u8] = include_bytes!("../../assets/icons/users.svg");
pub const VIDEO: &[u8] = include_bytes!("../../assets/icons/video.svg");
pub const VOLUME_2: &[u8] = include_bytes!("../../assets/icons/volume-2.svg");
pub const X_CIRCLE: &[u8] = include_bytes!("../../assets/icons/x-circle.svg");
pub const X: &[u8] = include_bytes!("../../assets/icons/x.svg");
pub const ZAP: &[u8] = include_bytes!("../../assets/icons/zap.svg");

/// Maps common emoji/symbol page icons to crisp Lucide vector SVGs so cards and rows
/// never display blank boxes or ellipsis placeholders when a font lacks color emoji.
pub fn icon_for_emoji(s: &str) -> &'static [u8] {
    match s.trim() {
        "✦" | "✨" | "🌟" | "⭐" => SPARKLES,
        "✅" | "☑" | "☑\u{fe0f}" | "☐" | "✓" => CHECK_SQUARE,
        "🎨" | "🖌" | "🖌\u{fe0f}" => PALETTE,
        "📅" | "🗓" | "🗓\u{fe0f}" => CALENDAR,
        "🗄" | "🗄\u{fe0f}" | "📊" | "📈" => DATABASE,
        "💡" => SPARKLES,
        "📁" | "📂" => FOLDER,
        "🔒" => LOCK,
        "🏷" | "🏷\u{fe0f}" => TAG,
        "❤" | "❤\u{fe0f}" => HEART,
        "🧭" | "🗺" | "🗺\u{fe0f}" => MAP_PIN,
        "⚡" => ZAP,
        _ => FILE_TEXT,
    }
}

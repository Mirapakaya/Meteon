use std::collections::BTreeMap;

use meteon_core::{
    assets::{
        is_attachment_referenced, remove_attachment_if_unreferenced, sanitize_filename,
        store_attachment_bytes,
    },
    commands::{
        EditorTrigger, apply_block_shortcut, backlinks_for_page, convert_block_kind,
        detect_editor_trigger, duplicate_block_by_id, page_ancestors, page_toc, resolve_page_link,
        set_block_caption_alt, set_block_color, set_block_language, set_code_wrap,
        set_page_options, sync_block_text, synced_source_exists, tab_add, tab_remove,
        table_add_col, table_add_row, table_move_row, table_remove_col, table_remove_row,
        table_set_cell, table_toggle_header, unsync_block,
    },
    editor::{Block, BlockDoc, BlockKind},
    markdown::{parse_markdown_blocks, serialize_blocks_markdown},
    model::{PageKind, PageMeta, ReadingFont},
};
use tempfile::tempdir;

fn mk_page(id: &str, parent: Option<&str>, title: &str) -> PageMeta {
    PageMeta {
        id: id.into(),
        parent_id: parent.map(str::to_string),
        title: title.into(),
        icon: None,
        cover: None,
        kind: PageKind::Page,
        tags: Vec::new(),
        favorite: false,
        locked: false,
        encrypted: false,
        archived_at: None,
        trashed_at: None,
        daily_date: None,
        order: 0,
        created_at: 100,
        updated_at: 100,
        last_opened_at: None,
        extra_frontmatter: BTreeMap::new(),
        file_path: None,
        comments: Vec::new(),
        small_text: false,
        full_width: false,
        font: None,
    }
}

#[test]
fn all_block_kinds_roundtrip_markdown_and_json() {
    let mut b_code = Block::new(BlockKind::Code, "fn main() {}");
    b_code.language = Some("rust".into());
    b_code.wrap = true;

    let mut b_diag = Block::new(BlockKind::Diagram, "graph LR\nA-->B");
    b_diag.language = Some("mermaid".into());

    let mut b_img = Block::new(BlockKind::Image, "Cover shot");
    b_img.target_id = Some(".meteon/assets/abc-shot.png".into());
    b_img.alt_text = Some("Cover shot".into());

    let mut b_vid = Block::new(BlockKind::Video, "Clip");
    b_vid.target_id = Some(".meteon/assets/abc-clip.mp4".into());

    let mut b_aud = Block::new(BlockKind::Audio, "Voice");
    b_aud.target_id = Some(".meteon/assets/abc-voice.m4a".into());

    let mut b_pdf = Block::new(BlockKind::Pdf, "Spec");
    b_pdf.target_id = Some(".meteon/assets/abc-spec.pdf".into());

    let mut b_file = Block::new(BlockKind::File, "Archive");
    b_file.target_id = Some(".meteon/assets/abc-data.zip".into());

    let mut b_bm = Block::new(BlockKind::Bookmark, "Docs");
    b_bm.target_id = Some("local://docs".into());

    let mut b_link = Block::new(BlockKind::PageLink, "Guide");
    b_link.target_id = Some("p-guide".into());

    let mut b_ep = Block::new(BlockKind::EmbeddedPage, "p-child");
    b_ep.target_id = Some("p-child".into());

    let mut b_ed = Block::new(BlockKind::EmbeddedDatabase, "db-1");
    b_ed.target_id = Some("db-1".into());

    let mut b_cv = Block::new(BlockKind::CanvasEmbed, "cv-1");
    b_cv.target_id = Some("cv-1".into());

    let mut b_sync = Block::new(BlockKind::SyncedBlock, "Shared text");
    b_sync.target_id = Some("src-1".into());

    let mut b_btn = Block::new(BlockKind::Button, "Add note");
    b_btn.target_id = Some("add_page".into());

    let mut b_th = Block::new(BlockKind::ToggleHeading, "Details");
    b_th.expanded = false;

    let mut b_cols = Block::new(BlockKind::Columns, "");
    b_cols.table_rows = vec![vec!["Left".into(), "Right".into()]];

    let mut b_tabs = Block::new(BlockKind::Tabs, "");
    b_tabs.table_rows = vec![
        vec!["One".into(), "Alpha".into()],
        vec!["Two".into(), "Beta".into()],
    ];

    let mut b_table = Block::new(BlockKind::Table, "");
    b_table.table_rows = vec![
        vec!["Item".into(), "Count".into()],
        vec!["Tea".into(), "2".into()],
    ];

    let mut b_todo = Block::new(BlockKind::Todo, "Buy milk");
    b_todo.checked = true;
    b_todo.indent = 1;

    let doc = BlockDoc {
        blocks: vec![
            Block::new(BlockKind::Paragraph, "Hello world — తెలుగు 🚀"),
            Block::new(BlockKind::Heading1, "H1"),
            Block::new(BlockKind::Heading2, "H2"),
            Block::new(BlockKind::Heading3, "H3"),
            Block::new(BlockKind::Heading4, "H4"),
            Block::new(BlockKind::BulletList, "Bullet"),
            Block::new(BlockKind::NumberedList, "First"),
            b_todo,
            Block::new(BlockKind::Toggle, "Open toggle"),
            b_th,
            Block::new(BlockKind::Quote, "Quote"),
            Block::new(BlockKind::Callout, "Note"),
            Block::new(BlockKind::Divider, ""),
            b_code,
            Block::new(BlockKind::Equation, "E=mc^2"),
            b_diag,
            Block::new(BlockKind::Contents, ""),
            Block::new(BlockKind::Breadcrumb, ""),
            b_table,
            b_cols,
            b_tabs,
            b_img,
            b_vid,
            b_aud,
            b_pdf,
            b_file,
            b_bm,
            b_link,
            b_ep,
            b_ed,
            b_cv,
            b_sync,
            b_btn,
            Block::new(BlockKind::DateMention, "2026-12-27"),
        ],
    };

    // Lossless JSON round-trip
    let json = serde_json::to_string(&doc).expect("serialize json");
    let json_rt: BlockDoc = serde_json::from_str(&json).expect("deserialize json");
    assert_eq!(doc, json_rt);

    // Readable Markdown round-trip preserves every single block kind and count
    let md = serialize_blocks_markdown(&doc);
    let parsed = parse_markdown_blocks(&md);
    assert_eq!(parsed.blocks.len(), doc.blocks.len(), "md:\n{md}");
    for (orig, rt) in doc.blocks.iter().zip(parsed.blocks.iter()) {
        assert_eq!(orig.kind, rt.kind, "mismatch for kind {:?}", orig.kind);
    }
    assert_eq!(parsed.blocks[0].text, "Hello world — తెలుగు 🚀");
    assert_eq!(parsed.blocks[7].indent, 1);
    assert!(parsed.blocks[7].checked);
    assert!(!parsed.blocks[9].expanded);
    assert_eq!(parsed.blocks[13].language.as_deref(), Some("rust"));
    assert_eq!(parsed.blocks[15].language.as_deref(), Some("mermaid"));
    assert_eq!(parsed.blocks[19].table_rows, vec![vec!["Left", "Right"]]);
    assert_eq!(
        parsed.blocks[20].table_rows,
        vec![vec!["One", "Alpha"], vec!["Two", "Beta"]]
    );
    assert_eq!(parsed.blocks[27].target_id.as_deref(), Some("p-guide"));
    assert_eq!(parsed.blocks[31].target_id.as_deref(), Some("src-1"));
    assert_eq!(parsed.blocks[33].text, "2026-12-27");
}

#[test]
fn markdown_shortcuts_and_inline_triggers_work() {
    assert_eq!(
        apply_block_shortcut("# Title"),
        Some((BlockKind::Heading1, "Title".into(), false))
    );
    assert_eq!(
        apply_block_shortcut("#### Small"),
        Some((BlockKind::Heading4, "Small".into(), false))
    );
    assert_eq!(
        apply_block_shortcut("- Item"),
        Some((BlockKind::BulletList, "Item".into(), false))
    );
    assert_eq!(
        apply_block_shortcut("1. Step"),
        Some((BlockKind::NumberedList, "Step".into(), false))
    );
    assert_eq!(
        apply_block_shortcut("[] Task"),
        Some((BlockKind::Todo, "Task".into(), false))
    );
    assert_eq!(
        apply_block_shortcut("[x] Done"),
        Some((BlockKind::Todo, "Done".into(), true))
    );
    assert_eq!(
        apply_block_shortcut("> Quote"),
        Some((BlockKind::Quote, "Quote".into(), false))
    );
    assert_eq!(
        apply_block_shortcut("\" Spoken"),
        Some((BlockKind::Quote, "Spoken".into(), false))
    );
    assert_eq!(
        apply_block_shortcut("---"),
        Some((BlockKind::Divider, String::new(), false))
    );
    assert_eq!(
        apply_block_shortcut("```"),
        Some((BlockKind::Code, String::new(), false))
    );
    assert_eq!(apply_block_shortcut("plain"), None);

    assert_eq!(
        detect_editor_trigger("/hea"),
        Some(EditorTrigger::Slash("hea".into()))
    );
    assert_eq!(
        detect_editor_trigger("Meet @tod"),
        Some(EditorTrigger::Mention("tod".into()))
    );
    assert_eq!(
        detect_editor_trigger("See [[Des"),
        Some(EditorTrigger::WikiLink("Des".into()))
    );
    assert_eq!(detect_editor_trigger("[[Closed]]"), None);
}

#[test]
fn table_tabs_colors_duplicate_and_turn_into_commands() {
    let mut doc = BlockDoc {
        blocks: vec![Block::new(BlockKind::Table, "")],
    };
    let bid = doc.blocks[0].id.clone();

    assert!(table_add_row(&mut doc, &bid));
    assert_eq!(doc.blocks[0].table_rows.len(), 3);
    assert!(table_add_col(&mut doc, &bid));
    assert_eq!(doc.blocks[0].table_rows[0].len(), 3);
    assert!(table_set_cell(&mut doc, &bid, 1, 2, "42".into()));
    assert_eq!(doc.blocks[0].table_rows[1][2], "42");
    assert!(table_move_row(&mut doc, &bid, 1, 2));
    assert_eq!(doc.blocks[0].table_rows[2][2], "42");
    assert!(table_toggle_header(&mut doc, &bid));
    assert!(!doc.blocks[0].header_row);
    assert!(table_remove_row(&mut doc, &bid, 2));
    assert!(table_remove_col(&mut doc, &bid, 2));

    // Tabs add/remove keep at least 1 tab
    let tab_blk = Block::new(BlockKind::Tabs, "");
    let tid = tab_blk.id.clone();
    doc.blocks.push(tab_blk);
    assert!(tab_add(&mut doc, &tid));
    assert_eq!(doc.blocks[1].table_rows.len(), 3);
    assert!(tab_remove(&mut doc, &tid, 0));
    assert!(tab_remove(&mut doc, &tid, 0));
    assert!(!tab_remove(&mut doc, &tid, 0));

    // Color, language, wrap, caption/alt, duplicate, turn-into
    assert!(set_block_color(&mut doc, &bid, Some("blue".into()), None));
    assert_eq!(doc.blocks[0].style.color.as_deref(), Some("blue"));
    assert!(set_block_language(&mut doc, &bid, Some("rust".into())));
    assert!(set_code_wrap(&mut doc, &bid, true));
    assert!(set_block_caption_alt(
        &mut doc,
        &bid,
        Some("Cap".into()),
        Some("Alt".into())
    ));
    let copy_id = duplicate_block_by_id(&mut doc, &bid).expect("duplicate");
    assert_ne!(copy_id, bid);
    assert!(convert_block_kind(&mut doc, &copy_id, BlockKind::Callout));
}

#[test]
fn synced_blocks_backlinks_ancestors_toc_and_page_options() {
    let mut pages = vec![
        mk_page("root", None, "Home"),
        mk_page("mid", Some("root"), "Projects"),
        mk_page("leaf", Some("mid"), "Notes"),
        mk_page("ref", None, "Index"),
    ];
    let mut docs = BTreeMap::new();

    let mut src = Block::new(BlockKind::SyncedBlock, "Initial");
    let src_id = src.id.clone();
    src.target_id = Some(src_id.clone());

    let mut copy = Block::new(BlockKind::SyncedBlock, "Initial");
    let copy_id = copy.id.clone();
    copy.target_id = Some(src_id.clone());

    let mut link = Block::new(BlockKind::PageLink, "Notes");
    link.target_id = Some("leaf".into());

    let mut broken = Block::new(BlockKind::PageLink, "Gone");
    broken.target_id = Some("missing-id".into());

    docs.insert(
        "leaf".into(),
        BlockDoc {
            blocks: vec![Block::new(BlockKind::Heading1, "Intro"), src],
        },
    );
    docs.insert(
        "ref".into(),
        BlockDoc {
            blocks: vec![copy, link.clone(), broken.clone()],
        },
    );

    // Sync propagates across pages
    let changed = sync_block_text(&mut docs, &src_id, "Updated everywhere");
    assert_eq!(changed.len(), 2);
    assert_eq!(docs["leaf"].blocks[1].text, "Updated everywhere");
    assert_eq!(docs["ref"].blocks[0].text, "Updated everywhere");
    assert!(synced_source_exists(&docs, &src_id));

    // Unsync turns copy into plain paragraph
    assert!(unsync_block(docs.get_mut("ref").unwrap(), &copy_id));
    assert_eq!(docs["ref"].blocks[0].kind, BlockKind::Paragraph);

    // Deleting source marks synced_source_exists false
    docs.get_mut("leaf").unwrap().blocks.remove(1);
    assert!(!synced_source_exists(&docs, &src_id));

    // Backlinks, resolve, ancestors, TOC
    assert_eq!(backlinks_for_page(&pages, &docs, "leaf")[0].0, "ref");
    assert_eq!(resolve_page_link(&pages, &link).unwrap().id, "leaf");
    assert!(resolve_page_link(&pages, &broken).is_none());
    let anc = page_ancestors(&pages, "leaf");
    assert_eq!(
        anc,
        vec![
            ("root".into(), "Home".into()),
            ("mid".into(), "Projects".into())
        ]
    );
    assert_eq!(page_toc(&docs["leaf"]).len(), 1);

    // Per-page options + locked guard
    set_page_options(
        &mut pages,
        "leaf",
        Some(true),
        Some(true),
        Some(Some(ReadingFont::Mono)),
        200,
    )
    .unwrap();
    assert!(pages[2].small_text);
    assert!(pages[2].full_width);
    assert_eq!(pages[2].font, Some(ReadingFont::Mono));
    pages[2].locked = true;
    assert!(set_page_options(&mut pages, "leaf", Some(false), None, None, 201).is_err());
}

#[test]
fn attachments_deduplicate_block_traversal_and_refcount() {
    let dir = tempdir().unwrap();
    let mut attachments = Vec::new();
    let bytes = b"hello attachment bytes";

    assert_eq!(
        sanitize_filename("../../evil/file name.png"),
        "file_name.png"
    );
    let a1 =
        store_attachment_bytes(dir.path(), &mut attachments, "../pic.png", bytes, None, 1).unwrap();
    let a2 =
        store_attachment_bytes(dir.path(), &mut attachments, "dup.png", bytes, None, 2).unwrap();
    assert_eq!(a1.id, a2.id);
    assert_eq!(attachments.len(), 1);
    assert!(dir.path().join(&a1.rel_path).is_file());

    let pages = vec![mk_page("p1", None, "Media")];
    let mut img = Block::new(BlockKind::Image, "pic");
    img.target_id = Some(a1.rel_path.clone());
    let mut docs = BTreeMap::new();
    docs.insert("p1".into(), BlockDoc { blocks: vec![img] });

    // Referenced attachment must NOT be deleted
    assert!(is_attachment_referenced(&pages, &docs, &a1.rel_path));
    assert!(
        !remove_attachment_if_unreferenced(dir.path(), &mut attachments, &pages, &docs, &a1.id)
            .unwrap()
    );
    assert!(dir.path().join(&a1.rel_path).is_file());

    // After removing the block reference, deletion removes metadata and file
    docs.get_mut("p1").unwrap().blocks.clear();
    assert!(
        remove_attachment_if_unreferenced(dir.path(), &mut attachments, &pages, &docs, &a1.id)
            .unwrap()
    );
    assert!(attachments.is_empty());
    assert!(!dir.path().join(&a1.rel_path).exists());
}

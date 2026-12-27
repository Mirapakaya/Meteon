//! Phase 1 regression tests (Bugs 1-14 + audit findings + full 20-block pass test).

use meteon_core::{
    AppPreferences, PageKind, PageMeta,
    assistant::{AiProvider, AssistantState, ProviderConfig},
    commands::*,
    database::{DatabaseRow, PropValue, PropertyDef, PropertyType},
    editor::{Block, BlockDoc, BlockKind},
    markdown::{parse_markdown_blocks, serialize_blocks_markdown},
    repository::{WorkspaceSnapshot, load_workspace_checked, save_dirty_workspace, save_workspace},
};
use std::collections::BTreeMap;
use std::fs;

fn mk_page(id: &str, parent: Option<&str>, title: &str, order: i64) -> PageMeta {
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
        order,
        created_at: 100,
        updated_at: 100,
        last_opened_at: Some(100),
        extra_frontmatter: BTreeMap::new(),
        file_path: Some(format!("{title}-{id}.md")),
        comments: Vec::new(),
        small_text: false,
        full_width: false,
        font: None,
    }
}

#[test]
fn bug1_split_backspace_delete_and_list_continuation() {
    let mut doc = BlockDoc {
        blocks: vec![
            Block::new(BlockKind::Heading1, "Hello World"),
            Block::new(BlockKind::BulletList, "First item"),
            Block::new(BlockKind::BulletList, ""),
        ],
    };
    let h1_id = doc.blocks[0].id.clone();
    let res = split_block_at(&mut doc, &h1_id, 6).expect("split H1");
    assert_eq!(doc.blocks[0].text, "Hello ");
    assert_eq!(doc.blocks[1].kind, BlockKind::Paragraph);
    assert_eq!(doc.blocks[1].text, "World");
    assert_eq!(res.focus_block_id, doc.blocks[1].id);

    // List item continues as BulletList
    let b1_id = doc.blocks[2].id.clone();
    split_block_at(&mut doc, &b1_id, 5).expect("split bullet");
    assert_eq!(doc.blocks[3].kind, BlockKind::BulletList);
    assert_eq!(doc.blocks[3].text, " item");

    // Empty indented list outdents first, then becomes Paragraph
    let empty_id = doc.blocks[4].id.clone();
    doc.blocks[4].indent = 1;
    split_block_at(&mut doc, &empty_id, 0).expect("outdent empty bullet");
    assert_eq!(doc.blocks[4].kind, BlockKind::BulletList);
    assert_eq!(doc.blocks[4].indent, 0);
    split_block_at(&mut doc, &empty_id, 0).expect("flatten empty bullet");
    assert_eq!(doc.blocks[4].kind, BlockKind::Paragraph);

    // Backspace at start of styled block turns into Paragraph first
    let h_id = doc.blocks[0].id.clone();
    backspace_at_start(&mut doc, &h_id).expect("backspace H1");
    assert_eq!(doc.blocks[0].kind, BlockKind::Paragraph);
    // Backspace at start of Paragraph index > 0 merges into previous
    let p_id = doc.blocks[1].id.clone();
    let merged = backspace_at_start(&mut doc, &p_id).expect("merge paragraph");
    assert_eq!(merged.focus_block_id, doc.blocks[0].id);
    assert_eq!(doc.blocks[0].text, "Hello World");

    // Delete block keeps at least one empty paragraph
    let only_id = doc.blocks[0].id.clone();
    while doc.blocks.len() > 1 {
        let id = doc.blocks.last().unwrap().id.clone();
        delete_block(&mut doc, &id).unwrap();
    }
    delete_block(&mut doc, &only_id).unwrap();
    assert_eq!(doc.blocks.len(), 1);
    assert_eq!(doc.blocks[0].kind, BlockKind::Paragraph);
    assert_eq!(doc.blocks[0].text, "");
}

#[test]
fn bug3_api_keys_never_serialize_into_workspace_json() {
    let dir = tempfile::tempdir().unwrap();
    let mut assistant = AssistantState::default();
    assistant.set_config(
        AiProvider::OpenAi,
        ProviderConfig {
            api_key: "sk-super-secret-xyz-999".into(),
            model: "gpt-4o".into(),
            base_url: "https://api.openai.com/v1".into(),
        },
    );
    let snap = WorkspaceSnapshot {
        version: 2,
        assistant,
        ..Default::default()
    };
    save_workspace(dir.path(), &snap, &BTreeMap::new()).unwrap();
    let raw = fs::read_to_string(dir.path().join(".meteon/workspace.json")).unwrap();
    assert!(
        !raw.contains("sk-super-secret-xyz-999"),
        "API key leaked into workspace.json!"
    );
    assert!(
        !raw.contains("api_key"),
        "api_key field leaked into workspace.json!"
    );
}

#[test]
fn bug4_history_coalesces_typing_and_tracks_title_toggle_and_move() {
    let mut hist = PageHistory::new(64);
    let d0 = BlockDoc {
        blocks: vec![Block::new(BlockKind::Todo, "")],
    };
    let mut d1 = d0.clone();
    d1.blocks[0].text = "Buy".into();
    // Typing burst: record before first char (t=1000) and before second char (t=1200) -> coalesced
    hist.record_edit("T".into(), d0.clone(), 1_000, true);
    hist.record_edit("T".into(), d1.clone(), 1_200, true);
    let mut d2 = d1.clone();
    d2.blocks[0].text = "Buy milk".into();
    // After >800ms pause -> new undo step before next typing burst
    hist.record_edit("T".into(), d1.clone(), 2_500, true);
    let mut d3 = d2.clone();
    d3.blocks[0].checked = true;
    // Toggle always pushes
    hist.record_edit("T".into(), d2.clone(), 2_600, false);

    let u1 = hist
        .undo(HistoryEntry {
            title: "T".into(),
            doc: d3,
        })
        .unwrap();
    assert!(!u1.doc.blocks[0].checked);
    assert_eq!(u1.doc.blocks[0].text, "Buy milk");
    let u2 = hist.undo(u1).unwrap();
    assert_eq!(u2.doc.blocks[0].text, "Buy");
    let u3 = hist.undo(u2).unwrap();
    assert_eq!(u3.doc.blocks[0].text, "");
}

#[test]
fn bug5_incremental_dirty_save_only_writes_changed_page() {
    let dir = tempfile::tempdir().unwrap();
    let p1 = mk_page("p1", None, "One", 0);
    let p2 = mk_page("p2", None, "Two", 1);
    let mut docs = BTreeMap::new();
    docs.insert(
        "p1".into(),
        BlockDoc {
            blocks: vec![Block::new(BlockKind::Paragraph, "alpha")],
        },
    );
    docs.insert(
        "p2".into(),
        BlockDoc {
            blocks: vec![Block::new(BlockKind::Paragraph, "beta")],
        },
    );
    let snap = WorkspaceSnapshot {
        version: 2,
        pages: vec![p1.clone(), p2.clone()],
        ..Default::default()
    };
    save_workspace(dir.path(), &snap, &docs).unwrap();
    let p2_path = dir.path().join(p2.file_path.as_ref().unwrap());
    let p2_before = fs::metadata(&p2_path).unwrap().modified().unwrap();

    std::thread::sleep(std::time::Duration::from_millis(50));
    docs.get_mut("p1").unwrap().blocks[0].text = "alpha edited".into();
    save_dirty_workspace(dir.path(), &snap, &docs, &["p1".into()], &[], false).unwrap();

    let p2_after = fs::metadata(&p2_path).unwrap().modified().unwrap();
    assert_eq!(p2_before, p2_after, "Unchanged page file was rewritten!");
    assert!(
        !dir.path().join(".meteon/journal.json").exists(),
        "Journal should clear after flush"
    );
}

#[test]
fn bug7_move_page_rejects_cycles_and_returns_all_valid_targets() {
    let mut pages = vec![
        mk_page("root", None, "Root", 0),
        mk_page("child", Some("root"), "Child", 1),
        mk_page("grand", Some("child"), "Grand", 2),
    ];
    for i in 0..12 {
        pages.push(mk_page(
            &format!("t{i}"),
            None,
            &format!("Target {i}"),
            3 + i,
        ));
    }
    assert!(can_move_page(&pages, "root", Some("root")).is_err());
    assert!(can_move_page(&pages, "root", Some("child")).is_err());
    assert!(can_move_page(&pages, "root", Some("grand")).is_err());
    assert!(move_page(&mut pages, "root", Some("grand")).is_err());

    let targets = valid_move_targets(&pages, "root", "");
    assert_eq!(
        targets.len(),
        12,
        "All 12 non-descendant targets must be returned (no take(6) cap)"
    );
    let filtered = valid_move_targets(&pages, "root", "Target 11");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id, "t11");
}

#[test]
fn bug8_trash_subtree_restore_delete_forever_and_empty_trash() {
    let dir = tempfile::tempdir().unwrap();
    let mut pages = vec![
        mk_page("p1", None, "Parent", 0),
        mk_page("p2", Some("p1"), "Child", 1),
        mk_page("p3", None, "Keep", 2),
    ];
    let mut docs = BTreeMap::new();
    for p in &pages {
        docs.insert(
            p.id.clone(),
            BlockDoc {
                blocks: vec![Block::new(BlockKind::Paragraph, &p.title)],
            },
        );
    }
    let mut snapshots = BTreeMap::new();
    let mut dbs = Vec::new();
    save_workspace(
        dir.path(),
        &WorkspaceSnapshot {
            version: 2,
            pages: pages.clone(),
            ..Default::default()
        },
        &docs,
    )
    .unwrap();

    // Trash parent -> child is trashed too
    let trashed = trash_page_subtree(&mut pages, "p1", 500).unwrap();
    assert_eq!(trashed.len(), 2);
    assert!(pages[0].trashed_at.is_some());
    assert!(pages[1].trashed_at.is_some());
    assert!(pages[2].trashed_at.is_none());

    // Restore child while parent is still trashed -> promoted to root!
    restore_page_subtree(&mut pages, "p2").unwrap();
    assert!(pages[1].trashed_at.is_none());
    assert_eq!(pages[1].parent_id, None);

    // Trash p2 again and delete forever -> removed from state and disk
    trash_page_subtree(&mut pages, "p2", 600).unwrap();
    let p2_md = dir.path().join("Child-p2.md");
    assert!(p2_md.exists());
    delete_page_forever(
        dir.path(),
        &mut pages,
        &mut docs,
        &mut snapshots,
        &mut dbs,
        "p2",
    )
    .unwrap();
    assert!(!pages.iter().any(|p| p.id == "p2"));
    assert!(!p2_md.exists());

    // Empty trash removes p1 and keeps p3
    let removed = empty_trash(dir.path(), &mut pages, &mut docs, &mut snapshots, &mut dbs).unwrap();
    assert_eq!(removed, 1);
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].id, "p3");
}

#[test]
fn bug9_corrupt_workspace_json_is_backed_up_and_never_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let state_dir = dir.path().join(".meteon");
    fs::create_dir_all(&state_dir).unwrap();
    let corrupt = b"{ invalid json !!! tasks_must_not_be_lost";
    fs::write(state_dir.join("workspace.json"), corrupt).unwrap();

    let out = load_workspace_checked(dir.path());
    assert!(out.read_only_corrupt, "Must enter read-only corrupt mode");
    assert!(out.warning.is_some(), "Must return a warning message");
    assert!(
        out.corrupt_backup.as_ref().is_some_and(|p| p.exists()),
        "Corrupt file must be backed up"
    );

    // Trying to save must refuse to overwrite corrupt workspace.json!
    let res = save_workspace(dir.path(), &out.snapshot, &out.docs);
    assert!(
        res.is_err(),
        "save_workspace must refuse to overwrite corrupt workspace.json"
    );
    let still = fs::read(state_dir.join("workspace.json")).unwrap();
    assert_eq!(
        still, corrupt,
        "Corrupt workspace.json must never be silently overwritten!"
    );
}

#[test]
fn bug12_new_database_row_has_no_hardcoded_status_or_date() {
    let mut db = new_empty_database("Projects", "📁", 100);
    db.properties.push(PropertyDef {
        id: "status".into(),
        name: "Status".into(),
        prop_type: PropertyType::Status,
        options: Vec::new(),
        hidden: false,
        formula: None,
        relation_db_id: None,
    });
    let row = add_database_row(&mut db, "Launch", BTreeMap::new(), 200);
    assert!(
        row.values.is_empty(),
        "New row must not inject hard-coded status/date values"
    );
}

#[test]
fn bug13_duplicate_page_preserves_parent_cover_tags_blocks_and_database() {
    let mut p1 = mk_page("p1", Some("folder-1"), "Spec", 0);
    p1.cover = Some("ocean".into());
    p1.icon = Some("✦".into());
    p1.tags = vec!["phase1".into(), "core".into()];
    p1.favorite = true;
    p1.kind = PageKind::Database;
    let mut db = new_empty_database("Spec DB", "🗄️", 100);
    db.id = "p1".into();
    db.rows.push(DatabaseRow {
        id: "r1".into(),
        title: "Row 1".into(),
        values: BTreeMap::from([("k".into(), PropValue::Text("v".into()))]),
        parent_row_id: None,
        created_at: 100,
        updated_at: 100,
    });
    let mut pages = vec![mk_page("folder-1", None, "Folder", 0), p1];
    let mut docs = BTreeMap::new();
    docs.insert(
        "p1".into(),
        BlockDoc {
            blocks: vec![
                Block::new(BlockKind::Heading1, "Title"),
                Block::new(BlockKind::Paragraph, "Body"),
            ],
        },
    );
    let mut dbs = vec![db];
    let new_id = duplicate_page(&mut pages, &mut docs, &mut dbs, "p1", 300).unwrap();
    let copy = pages.iter().find(|p| p.id == new_id).unwrap();
    assert_eq!(copy.parent_id.as_deref(), Some("folder-1"));
    assert_eq!(copy.cover.as_deref(), Some("ocean"));
    assert_eq!(copy.icon.as_deref(), Some("✦"));
    assert_eq!(copy.tags, vec!["phase1", "core"]);
    assert_eq!(copy.kind, PageKind::Database);
    assert_eq!(docs[&new_id].blocks.len(), 2);
    assert_ne!(docs[&new_id].blocks[0].id, docs["p1"].blocks[0].id);
    assert_eq!(dbs.len(), 2);
    assert_eq!(dbs[1].id, new_id);
    assert_eq!(dbs[1].rows.len(), 1);
    assert_ne!(dbs[1].rows[0].id, "r1");
}

#[test]
fn bug14_numbered_list_ordinals_reset_between_runs_and_indents() {
    let mut n1 = Block::new(BlockKind::NumberedList, "a");
    let mut n2 = Block::new(BlockKind::NumberedList, "b");
    let mut n2a = Block::new(BlockKind::NumberedList, "b1");
    n2a.indent = 1;
    let mut n3 = Block::new(BlockKind::NumberedList, "c");
    let mut p = Block::new(BlockKind::Paragraph, "break");
    let mut n4 = Block::new(BlockKind::NumberedList, "d");
    n1.indent = 0;
    n2.indent = 0;
    n3.indent = 0;
    p.indent = 0;
    n4.indent = 0;
    let doc = BlockDoc {
        blocks: vec![p.clone(), n1, n2, n2a, n3, p, n4],
    };
    assert_eq!(
        numbered_list_ordinals(&doc),
        vec![None, Some(1), Some(2), Some(1), Some(3), None, Some(1)]
    );
}

#[test]
fn locked_page_rejects_every_edit_path() {
    let mut p = mk_page("lock1", None, "Secret", 0);
    p.locked = true;
    let mut pages = vec![p];
    let mut docs: BTreeMap<String, BlockDoc> =
        BTreeMap::from([("lock1".into(), BlockDoc::with_empty_paragraph())]);
    assert!(rename_page(&mut pages, "lock1", "Hacked", 200).is_err());
    assert!(ensure_page_editable(&pages, "lock1").is_err());
    assert!(set_page_locked(&mut pages, "lock1", false, 201).is_ok());
    assert!(rename_page(&mut pages, "lock1", "Allowed", 202).is_ok());
    let _ = docs.remove("lock1");
}

#[test]
fn phase1_pass_test_20_mixed_blocks_roundtrip_losslessly() {
    let dir = tempfile::tempdir().unwrap();
    let p = mk_page("pass1", None, "Mixed 20", 0);
    let mut b_todo_done = Block::new(BlockKind::Todo, "Done item");
    b_todo_done.checked = true;
    let mut b_ind = Block::new(BlockKind::BulletList, "Nested bullet");
    b_ind.indent = 2;
    let mut b_code = Block::new(BlockKind::Code, "fn main() { println!(\"hi\"); }");
    b_code.language = Some("rust".into());
    let mut b_tog = Block::new(BlockKind::Toggle, "Collapsed section");
    b_tog.expanded = false;
    let mut b_tbl = Block::new(BlockKind::Table, "");
    b_tbl.table_rows = vec![vec!["A".into(), "B".into()], vec!["1".into(), "2".into()]];

    let mut doc = BlockDoc {
        blocks: vec![
            Block::new(BlockKind::Heading1, "Top Heading"),
            Block::new(
                BlockKind::Paragraph,
                "Intro line with Telugu తెలుగు and emoji 🚀",
            ),
            Block::new(BlockKind::Heading2, "Section Two"),
            Block::new(BlockKind::Heading3, "Sub Section"),
            Block::new(BlockKind::BulletList, "Bullet one"),
            b_ind,
            Block::new(BlockKind::NumberedList, "First"),
            Block::new(BlockKind::NumberedList, "Second"),
            Block::new(BlockKind::Todo, "Open task"),
            b_todo_done,
            b_tog,
            Block::new(BlockKind::Quote, "A wise quote"),
            Block::new(BlockKind::Callout, "Important callout"),
            Block::new(BlockKind::Divider, ""),
            b_code,
            Block::new(BlockKind::Equation, "E = mc^2"),
            b_tbl,
            Block::new(BlockKind::PageLink, "Other Page"),
            Block::new(BlockKind::DateMention, "2026-12-27"),
            Block::new(BlockKind::Paragraph, "Closing block"),
        ],
    };
    assert_eq!(doc.blocks.len(), 20);

    // Split, merge, delete, move, undo, redo
    let mut hist = PageHistory::new(64);
    hist.record_edit(p.title.clone(), doc.clone(), 1000, false);
    let last_id = doc.blocks[19].id.clone();
    split_block_at(&mut doc, &last_id, 7).unwrap();
    assert_eq!(doc.blocks.len(), 21);
    let new_tail = doc.blocks[20].id.clone();
    hist.record_edit(p.title.clone(), doc.clone(), 2000, false);
    backspace_at_start(&mut doc, &new_tail).unwrap();
    assert_eq!(doc.blocks.len(), 20);
    assert_eq!(doc.blocks[19].text, "Closing block");
    let del_id = doc.blocks[13].id.clone();
    delete_block(&mut doc, &del_id).unwrap();
    assert_eq!(doc.blocks.len(), 19);
    doc.move_block(0, 1);
    let undone = hist
        .undo(HistoryEntry {
            title: p.title.clone(),
            doc,
        })
        .unwrap();
    assert_eq!(undone.doc.blocks.len(), 21);
    let redone = hist.redo(undone).unwrap();
    assert_eq!(redone.doc.blocks.len(), 19);

    // Persist -> reopen -> byte-for-byte identical block doc (IDs, kinds, indent, flags, tables)!
    let docs = BTreeMap::from([("pass1".into(), redone.doc.clone())]);
    let snap = WorkspaceSnapshot {
        version: 2,
        prefs: AppPreferences::default(),
        pages: vec![p],
        expanded_tree_ids: vec!["pass1".into()],
        onboarding_complete: true,
        local_chats: vec!["Chat 1".into()],
        assistant_persona_name: "Nova".into(),
        ..Default::default()
    };
    save_workspace(dir.path(), &snap, &docs).unwrap();
    let reopened = load_workspace_checked(dir.path());
    assert_eq!(
        reopened.docs["pass1"], redone.doc,
        "Reopened blocks must be 100% identical!"
    );
    assert_eq!(reopened.snapshot.expanded_tree_ids, vec!["pass1"]);
    assert!(reopened.snapshot.onboarding_complete);
    assert_eq!(reopened.snapshot.local_chats, vec!["Chat 1"]);
    assert_eq!(reopened.snapshot.assistant_persona_name, "Nova");

    // Plain Markdown portability check too
    let md = serialize_blocks_markdown(&redone.doc);
    let parsed_md = parse_markdown_blocks(&md);
    assert!(
        parsed_md
            .blocks
            .iter()
            .any(|b| b.kind == BlockKind::Callout)
    );
    assert!(
        parsed_md
            .blocks
            .iter()
            .any(|b| b.kind == BlockKind::Toggle && !b.expanded)
    );
    assert!(
        parsed_md
            .blocks
            .iter()
            .any(|b| b.kind == BlockKind::BulletList && b.indent == 2)
    );
}

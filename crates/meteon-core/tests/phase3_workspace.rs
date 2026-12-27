use std::collections::BTreeMap;

use meteon_core::{
    commands::new_empty_database,
    commands::{
        add_page_comment, can_delete_workspace, delete_comment, edit_comment, flatten_page_tree,
        maybe_auto_snapshot, move_favorite_page, recent_pages, reply_to_comment,
        restore_page_subtree, set_comment_resolved, trash_page_subtree,
    },
    editor::{Block, BlockDoc, BlockKind},
    model::{PageKind, PageMeta},
    repository::{WorkspaceSnapshot, load_workspace_checked, save_workspace},
    search::search_workspace,
};
use tempfile::tempdir;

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
        updated_at: 100 + order,
        last_opened_at: Some(100 + order),
        extra_frontmatter: BTreeMap::new(),
        file_path: Some(format!("{id}.md")),
        comments: Vec::new(),
        small_text: false,
        full_width: false,
        font: None,
    }
}

#[test]
fn search_never_leaks_locked_or_encrypted_body_or_comments() {
    let mut locked = mk_page("l1", None, "Private Safe", 0);
    locked.locked = true;
    let mut enc = mk_page("e1", None, "Vault Key", 1);
    enc.encrypted = true;
    let mut open = mk_page("o1", None, "Daily Plan", 2);
    add_page_comment(
        std::slice::from_mut(&mut open),
        "o1",
        "Alex",
        "Check orchid shipment",
        None,
        50,
    )
    .unwrap();

    let mut pages = vec![locked, enc, open];
    let mut docs = BTreeMap::new();
    docs.insert(
        "l1".into(),
        BlockDoc {
            blocks: vec![Block::new(
                BlockKind::Paragraph,
                "SUPER_SECRET_LOCKED_TOKEN",
            )],
        },
    );
    docs.insert(
        "e1".into(),
        BlockDoc {
            blocks: vec![Block::new(BlockKind::Paragraph, "ENCRYPTED_CIPHER_TOKEN")],
        },
    );
    docs.insert(
        "o1".into(),
        BlockDoc {
            blocks: vec![Block::new(BlockKind::Paragraph, "Buy coffee beans")],
        },
    );

    assert!(search_workspace(&pages, &docs, &[], "SUPER_SECRET_LOCKED_TOKEN").is_empty());
    assert!(search_workspace(&pages, &docs, &[], "ENCRYPTED_CIPHER_TOKEN").is_empty());

    // Title match on locked page is redacted (no snippet)
    let title_hits = search_workspace(&pages, &docs, &[], "Private Safe");
    assert_eq!(title_hits.len(), 1);
    assert!(title_hits[0].locked_redacted);
    assert!(title_hits[0].snippet.is_empty());

    // Comment search hits unlocked page
    let comment_hits = search_workspace(&pages, &docs, &[], "orchid");
    assert_eq!(comment_hits.len(), 1);
    assert_eq!(comment_hits[0].match_source, "comment");
    assert!(comment_hits[0].snippet.contains("orchid"));

    // Database row search works
    let mut db = new_empty_database("Roadmap", "🗂️", 10);
    db.rows.push(meteon_core::database::DatabaseRow {
        id: "r1".into(),
        title: "Launch Alpha".into(),
        parent_row_id: None,
        values: BTreeMap::new(),
        created_at: 10,
        updated_at: 10,
    });
    let db_hits = search_workspace(&pages, &docs, &[db], "Launch");
    assert_eq!(db_hits.len(), 1);
    assert!(db_hits[0].is_database);

    // Locked page comment mutation rejected
    assert!(add_page_comment(&mut pages, "l1", "Alex", "nope", None, 90).is_err());
}

#[test]
fn recursive_tree_recents_and_favorite_reorder() {
    let mut p0 = mk_page("p0", None, "Root", 0);
    let mut p1 = mk_page("p1", Some("p0"), "Child", 1);
    let p2 = mk_page("p2", Some("p1"), "Grandchild", 2);
    let p3 = mk_page("p3", Some("p2"), "GreatGrandchild", 3);
    p0.favorite = true;
    p1.favorite = true;
    p0.last_opened_at = Some(500);
    p1.last_opened_at = Some(900);

    let mut pages = vec![p0, p1, p2, p3];
    let expanded = vec!["p0".into(), "p1".into(), "p2".into()];
    let flat = flatten_page_tree(&pages, &expanded, true);
    assert_eq!(flat.len(), 4);
    assert_eq!(flat[3].depth, 3);
    assert_eq!(flat[3].id, "p3");

    // Collapsed parent hides descendants
    let flat_c = flatten_page_tree(&pages, &["p0".into()], true);
    assert_eq!(flat_c.len(), 2);

    // Recents always sorts by last_opened_at DESC
    let rec = recent_pages(&pages, 2);
    assert_eq!(rec[0].id, "p1");
    assert_eq!(rec[1].id, "p0");

    // Favorite reorder swaps order
    assert!(move_favorite_page(&mut pages, "p1", -1));
    assert!(pages[1].order < pages[0].order);
}

#[test]
fn comments_autosnapshot_workspace_guard_and_trash_roundtrip() {
    let mut pages = vec![
        mk_page("root", None, "Parent", 0),
        mk_page("child", Some("root"), "Child", 1),
    ];
    let cid = add_page_comment(&mut pages, "root", "Alex", "First note", None, 100).unwrap();
    reply_to_comment(&mut pages, "root", &cid, "Alex", "Reply 1", 120).unwrap();
    edit_comment(&mut pages, "root", &cid, "Edited note").unwrap();
    set_comment_resolved(&mut pages, "root", &cid, true).unwrap();
    assert_eq!(pages[0].comments[0].body, "Edited note");
    assert_eq!(pages[0].comments[0].replies.len(), 1);
    assert!(pages[0].comments[0].resolved);
    set_comment_resolved(&mut pages, "root", &cid, false).unwrap();
    assert!(!pages[0].comments[0].resolved);
    delete_comment(&mut pages, "root", &cid).unwrap();
    assert!(pages[0].comments.is_empty());

    // Auto-snapshot throttle + skip unchanged
    let mut snaps = BTreeMap::new();
    let doc = BlockDoc {
        blocks: vec![Block::new(BlockKind::Paragraph, "v1")],
    };
    assert!(maybe_auto_snapshot(&mut snaps, &pages[0], &doc, 1000, 300));
    assert!(!maybe_auto_snapshot(&mut snaps, &pages[0], &doc, 1050, 300));
    assert!(!maybe_auto_snapshot(&mut snaps, &pages[0], &doc, 2000, 300));
    let doc2 = BlockDoc {
        blocks: vec![Block::new(BlockKind::Paragraph, "v2")],
    };
    assert!(maybe_auto_snapshot(&mut snaps, &pages[0], &doc2, 2000, 300));
    assert_eq!(snaps["root"].len(), 2);

    // Workspace delete guard
    assert!(can_delete_workspace("Work", "Work", 1).is_err());
    assert!(can_delete_workspace("Work", "wrong", 2).is_err());
    assert!(can_delete_workspace("Work", "Work", 2).is_ok());

    // Trash subtree -> save -> reload -> restore -> save -> reload
    let dir = tempdir().unwrap();
    let mut docs = BTreeMap::from([("root".into(), doc.clone()), ("child".into(), doc2.clone())]);
    trash_page_subtree(&mut pages, "root", 5000).unwrap();
    assert!(pages.iter().all(|p| p.trashed_at.is_some()));
    let snap = WorkspaceSnapshot {
        version: 2,
        prefs: Default::default(),
        pages: pages.clone(),
        databases: Vec::new(),
        tasks: Vec::new(),
        notifications: Vec::new(),
        canvas_doc: Default::default(),
        mindmaps: Vec::new(),
        flashcards: Vec::new(),
        custom_templates: Vec::new(),
        snapshots: snaps.clone(),
        assistant: Default::default(),
        expanded_tree_ids: vec!["root".into()],
        onboarding_complete: true,
        local_chats: Vec::new(),
        assistant_persona_name: "Assistant".into(),
        attachments: Vec::new(),
    };
    save_workspace(dir.path(), &snap, &docs).unwrap();
    let mut loaded = load_workspace_checked(dir.path());
    assert!(loaded.snapshot.pages.iter().all(|p| p.trashed_at.is_some()));
    restore_page_subtree(&mut loaded.snapshot.pages, "root").unwrap();
    save_workspace(dir.path(), &loaded.snapshot, &docs).unwrap();
    let reopened = load_workspace_checked(dir.path());
    assert!(
        reopened
            .snapshot
            .pages
            .iter()
            .all(|p| p.trashed_at.is_none())
    );
    assert_eq!(reopened.docs["child"].blocks[0].text, "v2");
    let _ = docs.remove("missing");
}

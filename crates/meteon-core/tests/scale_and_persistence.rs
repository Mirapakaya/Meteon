use std::collections::BTreeMap;

use meteon_core::{
    editor::{Block, BlockDoc, BlockKind},
    model::{AppPreferences, PageKind, PageMeta},
    repository::{WorkspaceSnapshot, load_workspace, save_workspace},
    search::search_pages,
};

#[test]
fn thousand_page_workspace_persists_reopens_and_searches() {
    let dir = tempfile::tempdir().unwrap();
    let mut pages = Vec::with_capacity(1000);
    let mut docs = BTreeMap::new();
    for i in 0..1000 {
        let id = format!("p-{i:04}");
        let title = if i == 777 {
            "Quantum Needle".to_string()
        } else {
            format!("Note {i:04}")
        };
        pages.push(PageMeta {
            id: id.clone(),
            parent_id: None,
            title: title.clone(),
            icon: None,
            cover: None,
            kind: PageKind::Page,
            tags: if i % 10 == 0 {
                vec!["milestone".into()]
            } else {
                vec!["general".into()]
            },
            favorite: i == 777,
            locked: false,
            encrypted: false,
            archived_at: None,
            trashed_at: None,
            daily_date: None,
            order: i as i64,
            created_at: 1000 + i as i64,
            updated_at: 1000 + i as i64,
            last_opened_at: None,
            extra_frontmatter: BTreeMap::new(),
            file_path: Some(format!("Note-{i:04}.md")),
            comments: Vec::new(),
            small_text: false,
            full_width: false,
            font: None,
        });
        docs.insert(
            id,
            BlockDoc {
                blocks: vec![Block::new(
                    BlockKind::Paragraph,
                    format!("Body content for entry {i}"),
                )],
            },
        );
    }
    let snap = WorkspaceSnapshot {
        version: 1,
        prefs: AppPreferences::default(),
        pages,
        ..Default::default()
    };
    save_workspace(dir.path(), &snap, &docs).unwrap();

    let (reloaded, reloaded_docs, existed) = load_workspace(dir.path());
    assert!(existed);
    assert_eq!(reloaded.pages.len(), 1000);
    assert_eq!(reloaded_docs.len(), 1000);
    let hits = search_pages(&reloaded.pages, &reloaded_docs, "quantum needle");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].title, "Quantum Needle");
}

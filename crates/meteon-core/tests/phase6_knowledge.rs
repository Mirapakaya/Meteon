use meteon_core::{
    canvas::{CanvasDoc, HandwritingStroke, StrokePoint},
    editor::{Block, BlockDoc, BlockKind},
    flashcards::{Flashcard, ReviewRating, due_count, filter_cards, list_decks},
    graph::{build_graph, layout_nodes},
    import_export::{delete_tag, rename_tag},
    mindmap::MindMapDoc,
    model::{PageKind, PageMeta},
    pdf_notes::{PdfAnnotationDoc, PdfHighlight, PdfStickyNote},
    repository::{WorkspaceSnapshot, load_workspace_checked, save_workspace},
};
use std::collections::BTreeMap;

fn page(id: &str, title: &str, tags: Vec<&str>) -> PageMeta {
    PageMeta {
        id: id.into(),
        parent_id: None,
        title: title.into(),
        icon: None,
        cover: None,
        kind: PageKind::Page,
        tags: tags.into_iter().map(str::to_string).collect(),
        favorite: false,
        locked: false,
        encrypted: false,
        archived_at: None,
        trashed_at: None,
        daily_date: None,
        order: 0,
        created_at: 1,
        updated_at: 1,
        last_opened_at: None,
        extra_frontmatter: BTreeMap::new(),
        file_path: Some(format!("{title}.md")),
        comments: Vec::new(),
        small_text: false,
        full_width: false,
        font: None,
    }
}

#[test]
fn canvas_persists_nodes_edges_colors_and_strokes_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = CanvasDoc::default();
    let a = c.add_node("text", "Problem", 16.0, 24.0);
    let b = c.add_node("sticky", "Solution", 220.0, 48.0);
    assert!(c.set_node_color(&b, Some("#FDE68A".into())));
    assert!(c.update_node_text(&a, "Core Problem"));
    c.connect(&a, &b, Some("leads to".into()));
    // Duplicate edge ignored
    c.connect(&a, &b, None);
    assert_eq!(c.edges.len(), 1);
    c.add_stroke(HandwritingStroke {
        id: "st1".into(),
        points: vec![StrokePoint {
            x: 10.0,
            y: 12.0,
            pressure: 0.6,
        }],
        color: "#2783DE".into(),
        width: 2.5,
        eraser: false,
    });
    assert!(c.undo_stroke());
    assert!(c.redo_stroke());
    let snap = WorkspaceSnapshot {
        version: 2,
        canvas_doc: c,
        ..Default::default()
    };
    save_workspace(dir.path(), &snap, &BTreeMap::new()).unwrap();
    assert!(dir.path().join("Workspace.canvas").is_file());

    let loaded = load_workspace_checked(dir.path()).snapshot.canvas_doc;
    assert_eq!(loaded.nodes.len(), 2);
    assert_eq!(loaded.nodes[0].text, "Core Problem");
    assert_eq!(loaded.nodes[1].color.as_deref(), Some("#FDE68A"));
    assert_eq!(loaded.edges.len(), 1);
    assert_eq!(loaded.strokes.len(), 1);
}

#[test]
fn mindmap_persists_branches_rename_collapse_and_canvas_export() {
    let dir = tempfile::tempdir().unwrap();
    let mut mm = MindMapDoc::new("mm-1".into(), "Product Plan".into());
    mm.add_child("root", "n1".into(), "Research".into(), "#2783DE".into());
    mm.add_child("n1", "n2".into(), "Interviews".into(), "#448361".into());
    assert!(mm.rename_node("root", "Roadmap"));
    assert_eq!(mm.title, "Roadmap");
    assert!(mm.set_node_color("n2", "#D9730D"));
    assert_eq!(mm.depth_of("n2"), 2);
    mm.toggle_collapsed("n1");
    assert_eq!(mm.visible_nodes().len(), 2);
    assert_eq!(mm.to_canvas_doc().edges.len(), 1);

    let snap = WorkspaceSnapshot {
        version: 2,
        mindmaps: vec![mm],
        ..Default::default()
    };
    save_workspace(dir.path(), &snap, &BTreeMap::new()).unwrap();

    let reloaded = load_workspace_checked(dir.path()).snapshot.mindmaps;
    assert_eq!(reloaded.len(), 1);
    assert_eq!(reloaded[0].title, "Roadmap");
    assert_eq!(reloaded[0].nodes.len(), 3);
    assert!(reloaded[0].nodes[1].collapsed);
}

#[test]
fn graph_tracks_links_backlinks_orphans_broken_links_and_layout() {
    let pages = vec![
        page("p1", "Home Hub", vec!["index"]),
        page("p2", "Design Notes", vec!["ui"]),
        page("p3", "Lonely Note", vec![]),
    ];
    let docs = BTreeMap::from([
        (
            "p1".into(),
            BlockDoc {
                blocks: vec![Block::new(
                    BlockKind::Paragraph,
                    "Read [[Design Notes|specs]] and [[Missing Page]].",
                )],
            },
        ),
        (
            "p2".into(),
            BlockDoc {
                blocks: vec![Block::new(BlockKind::Paragraph, "Back to [[Home Hub]].")],
            },
        ),
        ("p3".into(), BlockDoc::with_empty_paragraph()),
    ]);
    let g = build_graph(&pages, &docs);
    let sum = g.summarize(&pages);
    assert_eq!(sum.node_count, 3);
    assert_eq!(sum.edge_count, 2);
    assert_eq!(sum.orphans, vec!["p3"]);
    assert_eq!(g.broken_links, vec![("p1".into(), "Missing Page".into())]);
    assert!(g.neighbors_of("p1").contains("p2"));
    assert!(!g.neighbors_of("p1").contains("p3"));
    let pos = layout_nodes(
        &["p1".into(), "p2".into(), "p3".into()],
        Some("p1"),
        360.0,
        280.0,
    );
    assert_eq!(pos.get("p1"), Some(&(180.0, 140.0)));
    assert_eq!(pos.len(), 3);
}

#[test]
fn flashcards_sm2_decks_due_count_and_persistence() {
    let dir = tempfile::tempdir().unwrap();
    let mut c1 = Flashcard {
        id: "f1".into(),
        deck: "Systems".into(),
        question: "Atomic save pattern?".into(),
        answer: "Write temp file then rename".into(),
        interval_days: 0,
        ease: 2.5,
        reps: 0,
        due_at: 100,
    };
    let c2 = Flashcard {
        id: "f2".into(),
        deck: "Design".into(),
        question: "Minimum touch target?".into(),
        answer: "48dp".into(),
        interval_days: 3,
        ease: 2.5,
        reps: 2,
        due_at: 500_000,
    };
    assert_eq!(due_count(&[c1.clone(), c2.clone()], None, 200), 1);
    assert_eq!(c1.next_interval_days(ReviewRating::Good).0, 1);
    c1.review(ReviewRating::Good, 200);
    assert_eq!(c1.reps, 1);
    assert_eq!(due_count(&[c1.clone(), c2.clone()], None, 200), 0);
    let decks = list_decks(&[c1.clone(), c2.clone()]);
    assert_eq!(decks, vec!["Design", "Systems"]);
    assert_eq!(
        filter_cards(&[c1.clone(), c2.clone()], Some("Systems")).len(),
        1
    );

    let snap = WorkspaceSnapshot {
        version: 2,
        flashcards: vec![c1, c2],
        ..Default::default()
    };
    save_workspace(dir.path(), &snap, &BTreeMap::new()).unwrap();
    let loaded = load_workspace_checked(dir.path()).snapshot.flashcards;
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded[0].reps, 1);
}

#[test]
fn tags_rename_delete_and_pdf_sidecars_persist() {
    let dir = tempfile::tempdir().unwrap();
    let mut pages = vec![
        page("p1", "Alpha", vec!["draft", "rust"]),
        page("p2", "Beta", vec!["draft"]),
    ];
    assert_eq!(rename_tag(&mut pages, "draft", "review"), 2);
    assert_eq!(pages[0].tags, vec!["review", "rust"]);
    assert_eq!(delete_tag(&mut pages, "review"), 2);
    assert_eq!(pages[0].tags, vec!["rust"]);
    assert!(pages[1].tags.is_empty());

    let mut pdf = PdfAnnotationDoc {
        pdf_rel_path: "Docs/Guide.pdf".into(),
        page_count: 3,
        extracted_pages: vec![
            "Introduction to local markdown storage.".into(),
            "Encrypted vaults protect private notes.".into(),
        ],
        ..Default::default()
    };
    pdf.highlights.push(PdfHighlight {
        id: "h1".into(),
        page_index: 1,
        quote: "Encrypted vaults".into(),
        note: "AES-256-GCM".into(),
        color: "#FDE68A".into(),
        rect: [0.05, 0.1, 0.5, 0.04],
        created_at: 42,
    });
    pdf.sticky_notes.push(PdfStickyNote {
        id: "s1".into(),
        page_index: 0,
        x: 0.2,
        y: 0.4,
        text: "Verify UTF-8 search".into(),
        color: "#BFDBFE".into(),
    });
    pdf.save(dir.path()).unwrap();

    let sidecars = PdfAnnotationDoc::list_sidecars(dir.path());
    assert_eq!(sidecars, vec!["Docs/Guide.pdf"]);
    let loaded = PdfAnnotationDoc::load(dir.path(), "Docs/Guide.pdf");
    assert_eq!(loaded.highlights.len(), 1);
    assert_eq!(loaded.sticky_notes.len(), 1);
    assert_eq!(loaded.search_text("encrypted").len(), 1);
    PdfAnnotationDoc::delete_sidecar(dir.path(), "Docs/Guide.pdf").unwrap();
    assert!(PdfAnnotationDoc::list_sidecars(dir.path()).is_empty());
}

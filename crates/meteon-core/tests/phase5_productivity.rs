use std::collections::BTreeMap;

use meteon_core::{
    commands::new_empty_database,
    database::{PropValue, PropertyType, add_property},
    editor::BlockDoc,
    model::{NotificationItem, PageKind, PageMeta},
    tasks::{
        Priority, Recurrence, TaskFilter, TaskItem, add_subtask, calendar_day_agenda,
        delete_subtask, delete_task, filter_and_sort_tasks, sync_overdue_notifications,
        toggle_subtask,
    },
    templates::{CustomTemplate, TemplateCategory, builtin_templates},
};

fn mk_task(
    id: &str,
    title: &str,
    due: Option<&str>,
    prio: Priority,
    repeat: Recurrence,
) -> TaskItem {
    TaskItem {
        id: id.into(),
        page_id: None,
        title: title.into(),
        notes: String::new(),
        done: false,
        priority: prio,
        due_date: due.map(str::to_string),
        start_date: None,
        repeat,
        reminder_at: None,
        tags: Vec::new(),
        subtasks: Vec::new(),
        depends_on: Vec::new(),
    }
}

#[test]
fn task_filters_subtasks_recurrence_and_delete_cleanup() {
    let mut tasks = vec![
        mk_task(
            "t1",
            "Overdue task",
            Some("2026-12-20"),
            Priority::Urgent,
            Recurrence::None,
        ),
        mk_task(
            "t2",
            "Today recurring",
            Some("2026-12-27"),
            Priority::High,
            Recurrence::Weekly,
        ),
        mk_task(
            "t3",
            "Future task",
            Some("2027-01-05"),
            Priority::Low,
            Recurrence::None,
        ),
    ];
    tasks[2].depends_on.push("t1".into());
    assert!(tasks[2].is_blocked_by_open_task(&tasks));

    assert!(add_subtask(&mut tasks, "t2", "Draft"));
    assert!(add_subtask(&mut tasks, "t2", "Review"));
    assert!(toggle_subtask(&mut tasks, "t2", 0));
    assert_eq!(tasks[1].subtask_progress(), (1, 2));
    assert!(delete_subtask(&mut tasks, "t2", 1));
    assert_eq!(tasks[1].subtask_progress(), (1, 1));

    assert_eq!(
        filter_and_sort_tasks(&tasks, TaskFilter::Overdue, "2026-12-27").len(),
        1
    );
    assert_eq!(
        filter_and_sort_tasks(&tasks, TaskFilter::Today, "2026-12-27").len(),
        1
    );
    assert_eq!(
        filter_and_sort_tasks(&tasks, TaskFilter::Open, "2026-12-27").len(),
        3
    );

    // Completing recurring task spawns next occurrence with reset subtasks
    tasks[1].toggle_done();
    let next = tasks[1].next_occurrence("t2-next".into()).unwrap();
    assert_eq!(next.due_date.as_deref(), Some("2027-01-03"));
    assert_eq!(next.subtask_progress(), (0, 1));
    tasks.push(next);

    assert_eq!(
        filter_and_sort_tasks(&tasks, TaskFilter::Done, "2026-12-27").len(),
        1
    );

    // Deleting dependency cleans dangling depends_on
    assert!(delete_task(&mut tasks, "t1"));
    let t3 = tasks.iter().find(|t| t.id == "t3").unwrap();
    assert!(t3.depends_on.is_empty());
    assert!(!t3.is_blocked_by_open_task(&tasks));
}

#[test]
fn inbox_sync_dedupes_overdue_and_today_tasks() {
    let tasks = vec![
        mk_task(
            "a",
            "Pay rent",
            Some("2026-12-25"),
            Priority::Urgent,
            Recurrence::Monthly,
        ),
        mk_task(
            "b",
            "Read chapter",
            Some("2026-12-27"),
            Priority::Medium,
            Recurrence::None,
        ),
        mk_task(
            "c",
            "Next year",
            Some("2027-02-01"),
            Priority::Low,
            Recurrence::None,
        ),
    ];
    let mut notes: Vec<NotificationItem> = Vec::new();
    let added1 = sync_overdue_notifications(&tasks, &mut notes, "2026-12-27", 1000);
    assert_eq!(added1, 2);
    assert!(notes[0].body.contains("Overdue"));
    assert!(notes[1].body.contains("Due today"));

    // Calling again produces zero duplicates
    let added2 = sync_overdue_notifications(&tasks, &mut notes, "2026-12-27", 2000);
    assert_eq!(added2, 0);
    assert_eq!(notes.len(), 2);
}

#[test]
fn calendar_day_agenda_unifies_tasks_journal_and_databases() {
    let tasks = vec![
        mk_task(
            "t1",
            "Morning run",
            Some("2026-12-27"),
            Priority::Medium,
            Recurrence::Daily,
        ),
        mk_task(
            "t2",
            "Later",
            Some("2026-12-28"),
            Priority::Low,
            Recurrence::None,
        ),
    ];
    let pages = vec![PageMeta {
        id: "j1".into(),
        parent_id: None,
        title: "2026-12-27 Journal".into(),
        icon: None,
        cover: None,
        kind: PageKind::Journal,
        tags: Vec::new(),
        favorite: false,
        locked: false,
        encrypted: false,
        archived_at: None,
        trashed_at: None,
        daily_date: Some("2026-12-27".into()),
        order: 0,
        created_at: 1,
        updated_at: 1,
        last_opened_at: None,
        extra_frontmatter: BTreeMap::new(),
        file_path: None,
        comments: Vec::new(),
        small_text: false,
        full_width: false,
        font: None,
    }];
    let mut db = new_empty_database("Events", "📅", 1);
    let dp = add_property(&mut db, "Date", PropertyType::Date).unwrap();
    db.date_prop_id = Some(dp.clone());
    meteon_core::commands::add_database_row(
        &mut db,
        "Demo Day",
        BTreeMap::from([(dp, PropValue::Text("2026-12-27".into()))]),
        1,
    );

    let agenda = calendar_day_agenda("2026-12-27", &tasks, &pages, &[db]);
    assert_eq!(agenda.tasks.len(), 1);
    assert_eq!(agenda.journal_pages.len(), 1);
    assert_eq!(agenda.db_rows.len(), 1);
    assert_eq!(agenda.db_rows[0].2, "Demo Day");
}

#[test]
fn templates_catalog_and_custom_template_roundtrip() {
    let all = builtin_templates();
    assert_eq!(all.len(), 19);
    assert!(
        all.iter()
            .filter(|t| t.category == TemplateCategory::Planners)
            .count()
            >= 3
    );
    for t in &all {
        let doc: BlockDoc = t.build_doc();
        assert!(!doc.blocks.is_empty());
        assert!(!t.title.to_lowercase().contains("meeting"));
    }

    let custom = CustomTemplate {
        id: "ct-1".into(),
        title: "Sprint Checklist".into(),
        icon: "✓".into(),
        category: "Personal".into(),
        description: "Local custom template".into(),
        markdown: "## Goals\n- [ ] Ship Phase 5".into(),
    };
    let json = serde_json::to_string(&custom).unwrap();
    let back: CustomTemplate = serde_json::from_str(&json).unwrap();
    assert_eq!(back.title, "Sprint Checklist");
}

use std::collections::BTreeMap;
use std::time::Instant;

use meteon_core::{
    commands::{add_database_row, new_empty_database},
    database::{
        AutomationRule, ColorRule, DatabaseDef, FilterCombinator, FilterExpr, FilterOp, FilterRule,
        PropValue, PropertyDef, PropertyType, RollupOp, SortRule, add_property, add_select_option,
        bulk_delete_rows, bulk_set_value, calendar_month_map, chart_buckets, compute_column_total,
        delete_property, delete_row, duplicate_row, move_property, parse_place_coords,
        rename_property, resolve_property_display, resolve_property_value, run_button_property,
        sample_travel_database, set_parent_row, set_row_value, timeline_items,
        toggle_relation_link,
    },
    repository::{WorkspaceSnapshot, load_workspace, save_workspace},
};

#[test]
fn all_19_property_types_roundtrip_and_legacy_json_compat() {
    assert_eq!(PropertyType::ALL.len(), 19);
    let mut db = new_empty_database("Schema", "🗂️", 1);
    for (i, pt) in PropertyType::ALL.iter().enumerate() {
        add_property(&mut db, &format!("P{i} {}", pt.label()), *pt).unwrap();
    }
    assert_eq!(db.properties.len(), 19);
    let json = serde_json::to_string(&db).unwrap();
    let back: DatabaseDef = serde_json::from_str(&json).unwrap();
    assert_eq!(back.properties.len(), 19);

    // Simulate legacy pre-Phase-4 JSON missing new optional fields
    let legacy = r#"{
        "id":"db-old","name":"Old","icon":"","active_view":"table",
        "properties":[{"id":"t","name":"Tag","prop_type":"text","options":[],"hidden":false,"formula":null,"relation_db_id":null}],
        "rows":[],"filters":[],"sorts":[],"group_by":null,"color_rules":[],"automations":[]
    }"#;
    let parsed: DatabaseDef = serde_json::from_str(legacy).unwrap();
    assert_eq!(parsed.properties.len(), 1);
    assert_eq!(parsed.description, "");
    assert!(parsed.filter_expr.is_none());
}

#[test]
fn relation_rollup_formula_button_and_automations_work_together() {
    let mut tasks = new_empty_database("Tasks", "✅", 10);
    let hours_id = add_property(&mut tasks, "Hours", PropertyType::Number).unwrap();
    let done_id = add_property(&mut tasks, "Done", PropertyType::Checkbox).unwrap();
    let t1 = add_database_row(
        &mut tasks,
        "Design",
        BTreeMap::from([
            (hours_id.clone(), PropValue::Number(4.0)),
            (done_id.clone(), PropValue::Bool(true)),
        ]),
        10,
    );
    let t2 = add_database_row(
        &mut tasks,
        "Build",
        BTreeMap::from([
            (hours_id.clone(), PropValue::Number(8.0)),
            (done_id.clone(), PropValue::Bool(false)),
        ]),
        11,
    );

    let mut projects = new_empty_database("Projects", "📁", 10);
    let status_id = add_property(&mut projects, "Status", PropertyType::Status).unwrap();
    let rel_id = add_property(&mut projects, "Tasks", PropertyType::Relation).unwrap();
    projects
        .properties
        .iter_mut()
        .find(|p| p.id == rel_id)
        .unwrap()
        .relation_db_id = Some(tasks.id.clone());

    let roll_sum = add_property(&mut projects, "Total Hours", PropertyType::Rollup).unwrap();
    if let Some(p) = projects.properties.iter_mut().find(|p| p.id == roll_sum) {
        p.rollup_relation_prop_id = Some(rel_id.clone());
        p.rollup_target_prop_id = Some(hours_id.clone());
        p.rollup_op = Some(RollupOp::Sum);
    }

    let roll_pct = add_property(&mut projects, "Done Pct", PropertyType::Rollup).unwrap();
    if let Some(p) = projects.properties.iter_mut().find(|p| p.id == roll_pct) {
        p.rollup_relation_prop_id = Some(rel_id.clone());
        p.rollup_target_prop_id = Some(done_id.clone());
        p.rollup_op = Some(RollupOp::PercentChecked);
    }

    let bad_formula = add_property(&mut projects, "Broken", PropertyType::Formula).unwrap();
    projects
        .properties
        .iter_mut()
        .find(|p| p.id == bad_formula)
        .unwrap()
        .formula = Some("10 / 0".into());

    let btn_id = add_property(&mut projects, "Complete", PropertyType::Button).unwrap();
    if let Some(p) = projects.properties.iter_mut().find(|p| p.id == btn_id) {
        p.button_label = Some("Mark done".into());
        p.button_set_prop_id = Some(status_id.clone());
        p.button_set_value = Some("Done".into());
    }

    projects.automations.push(AutomationRule {
        id: "auto-1".into(),
        name: "Flag done".into(),
        trigger_status: "Done".into(),
        set_property: "flag".into(),
        set_value: "shipped".into(),
        enabled: true,
    });

    let p1 = add_database_row(&mut projects, "Meteon 4", BTreeMap::new(), 12);
    toggle_relation_link(&mut projects, &p1.id, &rel_id, &t1.id, 15);
    toggle_relation_link(&mut projects, &p1.id, &rel_id, &t2.id, 16);

    let all_dbs = vec![projects.clone(), tasks.clone()];
    let p_sum = projects
        .properties
        .iter()
        .find(|p| p.id == roll_sum)
        .unwrap();
    let p_pct = projects
        .properties
        .iter()
        .find(|p| p.id == roll_pct)
        .unwrap();
    let p_bad = projects
        .properties
        .iter()
        .find(|p| p.id == bad_formula)
        .unwrap();
    assert_eq!(
        resolve_property_display(&projects, &projects.rows[0], p_sum, &all_dbs, "Alex"),
        "12.00"
    );
    assert_eq!(
        resolve_property_display(&projects, &projects.rows[0], p_pct, &all_dbs, "Alex"),
        "50%"
    );
    assert!(
        resolve_property_display(&projects, &projects.rows[0], p_bad, &all_dbs, "Alex")
            .starts_with("#ERR:")
    );
    assert!(run_button_property(&mut projects, &p1.id, &btn_id, 20));
    assert_eq!(
        projects.rows[0].values.get("flag"),
        Some(&PropValue::Text("shipped".into()))
    );
    assert_eq!(
        resolve_property_value(
            &projects,
            &projects.rows[0],
            &PropertyDef::simple("prof", "Owner", PropertyType::Profile),
            &all_dbs,
            "Alex"
        ),
        PropValue::Text("Alex".into())
    );
}

#[test]
fn property_crud_subitem_cycles_bulk_csv_and_view_helpers() {
    let mut db = sample_travel_database(100);
    let extra = add_property(&mut db, "Region", PropertyType::Select).unwrap();
    add_select_option(&mut db, &extra, "Asia", "green").unwrap();
    rename_property(&mut db, &extra, "Area").unwrap();
    assert!(move_property(&mut db, &extra, -1));
    assert!(delete_property(&mut db, &extra));

    // Cycle-safe parent rows
    let r0 = db.rows[0].id.clone();
    let r1 = db.rows[1].id.clone();
    assert!(set_parent_row(&mut db, &r0, Some(&r0), 101).is_err());
    set_parent_row(&mut db, &r1, Some(&r0), 102).unwrap();
    assert!(set_parent_row(&mut db, &r0, Some(&r1), 103).is_err());
    assert!(delete_row(&mut db, &r0));
    assert!(
        db.rows
            .iter()
            .find(|r| r.id == r1)
            .unwrap()
            .parent_row_id
            .is_none()
    );

    // Duplicate + bulk ops
    let dup = duplicate_row(&mut db, &r1, 104).unwrap();
    assert_eq!(
        bulk_set_value(
            &mut db,
            &[r1.clone(), dup.clone()],
            "rating",
            PropValue::Number(3.0),
            105
        ),
        2
    );
    assert_eq!(bulk_delete_rows(&mut db, &[dup]), 1);

    // Offline place parser, calendar, timeline, chart, CSV with computed formula
    let (lbl, lat, lng) = parse_place_coords("Kyoto @ 35.0116, 135.7681").unwrap();
    assert_eq!(lbl, "Kyoto");
    assert!((lat - 35.0116).abs() < 1e-4 && (lng - 135.7681).abs() < 1e-4);
    assert!(parse_place_coords("999, 10").is_none());

    let db2 = sample_travel_database(100);
    let idx: Vec<usize> = (0..db2.rows.len()).collect();
    let cal = calendar_month_map(&db2, &idx, "date", 2026, 11);
    assert_eq!(cal.get("2026-11-12").map(|v| v.len()), Some(1));
    let (items, unsched, min_iso, max_iso) = timeline_items(&db2, &idx, "date", Some("end_date"));
    assert_eq!(items.len(), 3);
    assert!(unsched.is_empty());
    assert_eq!(min_iso.as_deref(), Some("2026-06-20"));
    assert_eq!(max_iso.as_deref(), Some("2027-02-12"));
    let buckets = chart_buckets(&db2, &idx, "status", &[], "");
    assert_eq!(buckets[0], ("Visited".into(), 2));
    assert_eq!(buckets[1], ("Planned".into(), 1));
    let csv = db2.export_csv_with_context(&[], "");
    assert!(csv.contains("100%") && csv.contains("Kyoto Autumn Walk"));

    // Color rule & nested FilterExpr on title
    let mut db3 = db2;
    db3.color_rules.push(ColorRule {
        property_id: "status".into(),
        equals: "Visited".into(),
        color: "green".into(),
    });
    db3.filter_expr = Some(FilterExpr::Group {
        combinator: FilterCombinator::And,
        items: vec![FilterExpr::Rule(FilterRule {
            property_id: "title".into(),
            op: FilterOp::Contains,
            value: "kyoto".into(),
        })],
    });
    let hits = db3.filtered_sorted_indices("", &[], "");
    assert_eq!(hits.len(), 1);
    let rating_prop = db3.properties.iter().find(|p| p.id == "rating").unwrap();
    assert_eq!(
        compute_column_total(&db3, &[0, 1, 2], rating_prop, RollupOp::Sum, &[], ""),
        "14.00"
    );
}

#[test]
fn thousand_row_database_filters_sorts_groups_and_persists_smoothly() {
    let mut db = new_empty_database("Large DB", "📊", 100);
    let st = add_property(&mut db, "Status", PropertyType::Status).unwrap();
    let num = add_property(&mut db, "Score", PropertyType::Number).unwrap();
    let dt = add_property(&mut db, "Date", PropertyType::Date).unwrap();
    let fx = add_property(&mut db, "Double", PropertyType::Formula).unwrap();
    db.properties
        .iter_mut()
        .find(|p| p.id == fx)
        .unwrap()
        .formula = Some("Score * 2".into());
    db.group_by = Some(st.clone());

    let statuses = ["To do", "In progress", "Done"];
    for i in 0..1000usize {
        add_database_row(
            &mut db,
            &format!("Item {i:04}"),
            BTreeMap::from([
                (st.clone(), PropValue::Text(statuses[i % 3].into())),
                (num.clone(), PropValue::Number((1000 - i) as f64)),
                (
                    dt.clone(),
                    PropValue::Text(format!("2026-{:02}-{:02}", (i % 12) + 1, (i % 28) + 1)),
                ),
            ]),
            100 + i as i64,
        );
    }

    db.filters.push(FilterRule {
        property_id: st.clone(),
        op: FilterOp::Equals,
        value: "Done".into(),
    });
    db.sorts.push(SortRule {
        property_id: num.clone(),
        ascending: true,
    });

    let start = Instant::now();
    let indices = db.filtered_sorted_indices("", &[], "");
    let groups = db.group_indices_ordered(&indices, Some(&st), &[], "");
    let elapsed = start.elapsed();

    assert_eq!(indices.len(), 333);
    let first_score = db.rows[indices[0]]
        .values
        .get(&num)
        .unwrap()
        .as_number()
        .unwrap();
    let last_score = db.rows[*indices.last().unwrap()]
        .values
        .get(&num)
        .unwrap()
        .as_number()
        .unwrap();
    assert!(first_score < last_score);
    assert_eq!(groups.len(), 3);
    assert!(
        elapsed.as_millis() < 250,
        "1,000-row filter+sort+group took too long: {elapsed:?}"
    );

    let target_id = db.rows[indices[0]].id.clone();
    set_row_value(&mut db, &target_id, &num, PropValue::Number(1.0), 9999);

    let dir = tempfile::tempdir().unwrap();
    let snap = WorkspaceSnapshot {
        version: 2,
        databases: vec![db],
        ..Default::default()
    };
    save_workspace(dir.path(), &snap, &BTreeMap::new()).unwrap();
    let (loaded, _, existed) = load_workspace(dir.path());
    assert!(existed);
    assert_eq!(loaded.databases.len(), 1);
    assert_eq!(loaded.databases[0].rows.len(), 1000);
    assert_eq!(loaded.databases[0].filters.len(), 1);
    assert_eq!(loaded.databases[0].sorts.len(), 1);
}

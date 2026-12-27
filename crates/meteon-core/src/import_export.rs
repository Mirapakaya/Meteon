use std::collections::BTreeSet;

use crate::clock::parse_iso_date;
use crate::graph::extract_wiki_links;
use crate::model::PageMeta;
use crate::tasks::TaskItem;

fn ics_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
}

/// Export personal tasks with due dates to RFC-5545 ICS calendar format (zero meetings).
pub fn export_tasks_ics(tasks: &[TaskItem]) -> String {
    let mut out = String::from(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Meteon//Local Workspace//EN\r\nCALSCALE:GREGORIAN\r\n",
    );
    for t in tasks {
        let Some(due) = t.due_date.as_deref() else {
            continue;
        };
        let Some((y, m, d)) = parse_iso_date(due) else {
            continue;
        };
        out.push_str("BEGIN:VEVENT\r\n");
        out.push_str(&format!("UID:{}@meteon.local\r\n", t.id));
        out.push_str(&format!("DTSTART;VALUE=DATE:{y:04}{m:02}{d:02}\r\n"));
        out.push_str(&format!("SUMMARY:{}\r\n", ics_escape(&t.title)));
        if !t.notes.trim().is_empty() {
            out.push_str(&format!("DESCRIPTION:{}\r\n", ics_escape(&t.notes)));
        }
        out.push_str(&format!(
            "STATUS:{}\r\n",
            if t.done { "COMPLETED" } else { "CONFIRMED" }
        ));
        out.push_str("END:VEVENT\r\n");
    }
    out.push_str("END:VCALENDAR\r\n");
    out
}

/// Discover broken `[[Wiki Links]]` across pages (Obsidian compatibility audit).
pub fn find_broken_links(pages: &[PageMeta], bodies: &[(String, String)]) -> Vec<(String, String)> {
    let titles: BTreeSet<String> = pages
        .iter()
        .filter(|p| p.trashed_at.is_none())
        .map(|p| p.display_title().to_lowercase())
        .collect();
    let mut broken = Vec::new();
    for (page_id, body) in bodies {
        for link in extract_wiki_links(body) {
            let clean = link.split('#').next().unwrap_or(&link).trim();
            if !clean.is_empty() && !titles.contains(&clean.to_lowercase()) {
                broken.push((page_id.clone(), clean.to_string()));
            }
        }
    }
    broken
}

/// Rename a tag across all live pages safely.
pub fn rename_tag(pages: &mut [PageMeta], old_tag: &str, new_tag: &str) -> usize {
    let clean = new_tag.trim().trim_start_matches('#').to_string();
    if clean.is_empty() {
        return 0;
    }
    let mut touched = 0;
    for p in pages {
        let mut changed = false;
        for t in &mut p.tags {
            if t.eq_ignore_ascii_case(old_tag) {
                *t = clean.clone();
                changed = true;
            }
        }
        if changed {
            p.tags.sort();
            p.tags.dedup();
            touched += 1;
        }
    }
    touched
}

/// Remove a tag from all pages.
pub fn delete_tag(pages: &mut [PageMeta], tag: &str) -> usize {
    let mut touched = 0;
    for p in pages {
        let before = p.tags.len();
        p.tags.retain(|t| !t.eq_ignore_ascii_case(tag));
        if p.tags.len() != before {
            touched += 1;
        }
    }
    touched
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::PageKind;
    use crate::tasks::{Priority, Recurrence};
    use std::collections::BTreeMap;

    fn mk_page(id: &str, title: &str, tags: Vec<&str>) -> PageMeta {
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
            created_at: 0,
            updated_at: 0,
            last_opened_at: None,
            extra_frontmatter: BTreeMap::new(),
            file_path: None,
            comments: vec![],
            small_text: false,
            full_width: false,
            font: None,
        }
    }

    #[test]
    fn exports_valid_ics_for_personal_tasks() {
        let tasks = vec![TaskItem {
            id: "t1".into(),
            page_id: None,
            title: "Read chapter, take notes".into(),
            notes: "Line 1\nLine 2".into(),
            done: false,
            priority: Priority::Medium,
            due_date: Some("2026-12-31".into()),
            start_date: None,
            repeat: Recurrence::None,
            reminder_at: None,
            tags: vec![],
            subtasks: vec![],
            depends_on: vec![],
        }];
        let ics = export_tasks_ics(&tasks);
        assert!(ics.contains("BEGIN:VCALENDAR"));
        assert!(ics.contains("DTSTART;VALUE=DATE:20261231"));
        assert!(ics.contains("Read chapter\\, take notes"));
        assert!(ics.contains("Line 1\\nLine 2"));
    }

    #[test]
    fn finds_broken_links_and_renames_or_deletes_tags() {
        let mut pages = vec![
            mk_page("1", "Index", vec!["draft", "home"]),
            mk_page("2", "Notes", vec!["draft"]),
        ];
        let broken = find_broken_links(
            &pages,
            &[(
                "1".into(),
                "Link to [[Notes]] and [[Missing Page#^b1]]".into(),
            )],
        );
        assert_eq!(broken, vec![("1".into(), "Missing Page".into())]);
        assert_eq!(rename_tag(&mut pages, "draft", "active"), 2);
        assert!(pages[0].tags.contains(&"active".to_string()));
        assert_eq!(delete_tag(&mut pages, "active"), 2);
        assert!(!pages[1].tags.contains(&"active".to_string()));
    }
}

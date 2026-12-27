use serde::{Deserialize, Serialize};

use crate::{
    clock::{days_in_month, format_ymd, parse_iso_date, shift_iso_days},
    database::{DatabaseDef, PropValue},
    model::{NotificationItem, PageMeta},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
    Urgent,
}

impl Priority {
    pub const ALL: &'static [Priority] = &[
        Priority::Low,
        Priority::Medium,
        Priority::High,
        Priority::Urgent,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
            Priority::Urgent => "Urgent",
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Priority::Urgent => 0,
            Priority::High => 1,
            Priority::Medium => 2,
            Priority::Low => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Recurrence {
    #[default]
    None,
    Daily,
    Weekdays,
    Weekly,
    Monthly,
    Yearly,
}

impl Recurrence {
    pub const ALL: &'static [Recurrence] = &[
        Recurrence::None,
        Recurrence::Daily,
        Recurrence::Weekdays,
        Recurrence::Weekly,
        Recurrence::Monthly,
        Recurrence::Yearly,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Recurrence::None => "Does not repeat",
            Recurrence::Daily => "Daily",
            Recurrence::Weekdays => "Weekdays",
            Recurrence::Weekly => "Weekly",
            Recurrence::Monthly => "Monthly",
            Recurrence::Yearly => "Yearly",
        }
    }

    /// Compute the next due date (ISO YYYY-MM-DD) from the given due date.
    pub fn next_date(self, from_iso: &str) -> Option<String> {
        match self {
            Recurrence::None => None,
            Recurrence::Daily => shift_iso_days(from_iso, 1),
            Recurrence::Weekdays => {
                let (y, m, d) = parse_iso_date(from_iso)?;
                let wd = crate::clock::weekday_mon0(y, m, d);
                let delta = match wd {
                    4 => 3, // Fri -> Mon
                    5 => 2, // Sat -> Mon
                    _ => 1,
                };
                shift_iso_days(from_iso, delta)
            }
            Recurrence::Weekly => shift_iso_days(from_iso, 7),
            Recurrence::Monthly => {
                let (y, m, d) = parse_iso_date(from_iso)?;
                let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
                let nd = d.min(days_in_month(ny, nm));
                Some(format_ymd(ny, nm, nd))
            }
            Recurrence::Yearly => {
                let (y, m, d) = parse_iso_date(from_iso)?;
                let ny = y + 1;
                let nd = d.min(days_in_month(ny, m));
                Some(format_ymd(ny, m, nd))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskFilter {
    #[default]
    Open,
    Today,
    Overdue,
    Done,
    All,
}

impl TaskFilter {
    pub const ALL: &'static [TaskFilter] = &[
        TaskFilter::Open,
        TaskFilter::Today,
        TaskFilter::Overdue,
        TaskFilter::Done,
        TaskFilter::All,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TaskFilter::Open => "Open",
            TaskFilter::Today => "Today",
            TaskFilter::Overdue => "Overdue",
            TaskFilter::Done => "Done",
            TaskFilter::All => "All",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskItem {
    pub id: String,
    pub page_id: Option<String>,
    pub title: String,
    pub notes: String,
    pub done: bool,
    pub priority: Priority,
    pub due_date: Option<String>,
    pub start_date: Option<String>,
    pub repeat: Recurrence,
    pub reminder_at: Option<i64>,
    pub tags: Vec<String>,
    pub subtasks: Vec<(String, bool)>,
    pub depends_on: Vec<String>,
}

impl TaskItem {
    pub fn toggle_done(&mut self) {
        self.done = !self.done;
    }

    pub fn subtask_progress(&self) -> (usize, usize) {
        let done = self.subtasks.iter().filter(|(_, d)| *d).count();
        (done, self.subtasks.len())
    }

    pub fn is_blocked_by_open_task(&self, all_tasks: &[TaskItem]) -> bool {
        self.depends_on
            .iter()
            .any(|dep_id| all_tasks.iter().any(|t| &t.id == dep_id && !t.done))
    }

    pub fn is_overdue(&self, today_iso: &str) -> bool {
        !self.done
            && self
                .due_date
                .as_deref()
                .is_some_and(|d| !d.is_empty() && d < today_iso)
    }

    /// When completing a recurring task, return the next scheduled occurrence.
    pub fn next_occurrence(&self, next_id: String) -> Option<TaskItem> {
        if self.repeat == Recurrence::None {
            return None;
        }
        let next_due = self
            .due_date
            .as_deref()
            .and_then(|d| self.repeat.next_date(d))?;
        Some(TaskItem {
            id: next_id,
            page_id: self.page_id.clone(),
            title: self.title.clone(),
            notes: self.notes.clone(),
            done: false,
            priority: self.priority,
            due_date: Some(next_due),
            start_date: self
                .start_date
                .as_deref()
                .and_then(|d| self.repeat.next_date(d)),
            repeat: self.repeat,
            reminder_at: None,
            tags: self.tags.clone(),
            subtasks: self
                .subtasks
                .iter()
                .map(|(s, _)| (s.clone(), false))
                .collect(),
            depends_on: Vec::new(),
        })
    }
}

pub fn filter_and_sort_tasks<'a>(
    tasks: &'a [TaskItem],
    filter: TaskFilter,
    today_iso: &str,
) -> Vec<&'a TaskItem> {
    let mut out: Vec<&TaskItem> = tasks
        .iter()
        .filter(|t| match filter {
            TaskFilter::Open => !t.done,
            TaskFilter::Today => !t.done && t.due_date.as_deref() == Some(today_iso),
            TaskFilter::Overdue => t.is_overdue(today_iso),
            TaskFilter::Done => t.done,
            TaskFilter::All => true,
        })
        .collect();
    out.sort_by(|a, b| {
        a.done
            .cmp(&b.done)
            .then_with(|| {
                a.due_date
                    .as_deref()
                    .unwrap_or("9999-99-99")
                    .cmp(b.due_date.as_deref().unwrap_or("9999-99-99"))
            })
            .then_with(|| a.priority.rank().cmp(&b.priority.rank()))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    out
}

pub fn delete_task(tasks: &mut Vec<TaskItem>, task_id: &str) -> bool {
    let before = tasks.len();
    tasks.retain(|t| t.id != task_id);
    if tasks.len() == before {
        return false;
    }
    for t in tasks.iter_mut() {
        t.depends_on.retain(|d| d != task_id);
    }
    true
}

pub fn add_subtask(tasks: &mut [TaskItem], task_id: &str, title: &str) -> bool {
    let clean = title.trim();
    if clean.is_empty() {
        return false;
    }
    if let Some(t) = tasks.iter_mut().find(|t| t.id == task_id) {
        t.subtasks.push((clean.to_string(), false));
        true
    } else {
        false
    }
}

pub fn toggle_subtask(tasks: &mut [TaskItem], task_id: &str, idx: usize) -> bool {
    if let Some(t) = tasks.iter_mut().find(|t| t.id == task_id)
        && let Some(sub) = t.subtasks.get_mut(idx)
    {
        sub.1 = !sub.1;
        return true;
    }
    false
}

pub fn delete_subtask(tasks: &mut [TaskItem], task_id: &str, idx: usize) -> bool {
    if let Some(t) = tasks.iter_mut().find(|t| t.id == task_id)
        && idx < t.subtasks.len()
    {
        t.subtasks.remove(idx);
        return true;
    }
    false
}

pub fn tasks_on_date<'a>(tasks: &'a [TaskItem], iso_date: &str) -> Vec<&'a TaskItem> {
    tasks
        .iter()
        .filter(|t| t.due_date.as_deref() == Some(iso_date))
        .collect()
}

/// Sync due-today and overdue open tasks into Inbox notifications without duplicates.
pub fn sync_overdue_notifications(
    tasks: &[TaskItem],
    notifications: &mut Vec<NotificationItem>,
    today_iso: &str,
    now_unix: i64,
) -> usize {
    let mut added = 0usize;
    for t in tasks {
        if t.done {
            continue;
        }
        let Some(due) = t.due_date.as_deref() else {
            continue;
        };
        if due.is_empty() || due > today_iso {
            continue;
        }
        let nid = format!("task-due-{}-{due}", t.id);
        if notifications.iter().any(|n| n.id == nid) {
            continue;
        }
        let body = if due < today_iso {
            format!("Overdue since {due} · Tasks")
        } else {
            "Due today · Tasks".to_string()
        };
        notifications.push(NotificationItem {
            id: nid,
            title: format!("Task: {}", t.title),
            body,
            page_id: t.page_id.clone(),
            due_at: t.reminder_at.unwrap_or(now_unix),
            read: false,
            archived: false,
        });
        added += 1;
    }
    added
}

#[derive(Debug, Clone)]
pub struct CalendarAgenda {
    pub tasks: Vec<TaskItem>,
    pub journal_pages: Vec<(String, String)>,
    pub db_rows: Vec<(String, String, String)>,
}

/// Build unified daily agenda across tasks, journal entries, and database Date rows.
pub fn calendar_day_agenda(
    iso_date: &str,
    tasks: &[TaskItem],
    pages: &[PageMeta],
    databases: &[DatabaseDef],
) -> CalendarAgenda {
    let day_tasks: Vec<TaskItem> = tasks
        .iter()
        .filter(|t| t.due_date.as_deref() == Some(iso_date))
        .cloned()
        .collect();
    let journal_pages: Vec<(String, String)> = pages
        .iter()
        .filter(|p| p.is_live() && p.daily_date.as_deref() == Some(iso_date))
        .map(|p| (p.id.clone(), p.display_title().to_string()))
        .collect();
    let mut db_rows = Vec::new();
    for db in databases {
        let Some(date_pid) = db.default_date_prop_id() else {
            continue;
        };
        for r in &db.rows {
            let val = r
                .values
                .get(date_pid)
                .map(PropValue::as_display)
                .unwrap_or_default();
            if val.starts_with(iso_date) {
                db_rows.push((db.id.clone(), db.name.clone(), r.title.clone()));
            }
        }
    }
    CalendarAgenda {
        tasks: day_tasks,
        journal_pages,
        db_rows,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarViewMode {
    Day,
    Week,
    Month,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_subtask_progress_counts_done() {
        let mut t = TaskItem {
            id: "1".into(),
            page_id: None,
            title: "Review notes".into(),
            notes: String::new(),
            done: false,
            priority: Priority::High,
            due_date: Some("2026-12-30".into()),
            start_date: None,
            repeat: Recurrence::Weekly,
            reminder_at: None,
            tags: vec![],
            subtasks: vec![("Step A".into(), true), ("Step B".into(), false)],
            depends_on: vec![],
        };
        assert_eq!(t.subtask_progress(), (1, 2));
        t.toggle_done();
        assert!(t.done);
        let next = t.next_occurrence("2".into()).unwrap();
        assert_eq!(next.due_date.as_deref(), Some("2027-01-06"));
        assert!(!next.done);
    }

    #[test]
    fn monthly_and_weekday_recurrence_clamp_correctly() {
        assert_eq!(
            Recurrence::Monthly.next_date("2026-01-31").as_deref(),
            Some("2026-02-28")
        );
        assert_eq!(
            Recurrence::Monthly.next_date("2024-01-31").as_deref(),
            Some("2024-02-29")
        );
        assert_eq!(
            Recurrence::Weekdays.next_date("2026-12-25").as_deref(),
            Some("2026-12-28")
        );
    }
}

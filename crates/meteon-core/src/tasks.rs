use serde::{Deserialize, Serialize};

use crate::clock::{days_in_month, format_ymd, parse_iso_date, shift_iso_days};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
    Urgent,
}

impl Priority {
    pub fn label(self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
            Priority::Urgent => "Urgent",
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

#[derive(Debug, Clone, Serialize, Deserialize)]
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

pub fn tasks_on_date<'a>(tasks: &'a [TaskItem], iso_date: &str) -> Vec<&'a TaskItem> {
    tasks
        .iter()
        .filter(|t| t.due_date.as_deref() == Some(iso_date))
        .collect()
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
            Recurrence::Weekdays.next_date("2026-12-25").as_deref(), // Friday
            Some("2026-12-28")                                       // Monday
        );
    }
}

use serde::{Deserialize, Serialize};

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
    Weekly,
    Monthly,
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
            tags: vec!["focus".into()],
            subtasks: vec![("Step 1".into(), true), ("Step 2".into(), false)],
            depends_on: Vec::new(),
        };
        assert_eq!(t.subtask_progress(), (1, 2));
        t.toggle_done();
        assert!(t.done);
    }
}

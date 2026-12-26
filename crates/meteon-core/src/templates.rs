use crate::editor::{Block, BlockDoc, BlockKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateCategory {
    Planners,
    Productivity,
    Learning,
    Personal,
    Trackers,
    Knowledge,
}

impl TemplateCategory {
    pub const ALL: &'static [TemplateCategory] = &[
        TemplateCategory::Planners,
        TemplateCategory::Productivity,
        TemplateCategory::Learning,
        TemplateCategory::Personal,
        TemplateCategory::Trackers,
        TemplateCategory::Knowledge,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TemplateCategory::Planners => "Planners",
            TemplateCategory::Productivity => "Productivity",
            TemplateCategory::Learning => "Learning",
            TemplateCategory::Personal => "Personal",
            TemplateCategory::Trackers => "Trackers",
            TemplateCategory::Knowledge => "Knowledge",
        }
    }
}

#[derive(Debug, Clone)]
pub struct BuiltinTemplate {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub category: TemplateCategory,
    pub description: &'static str,
    pub sections: &'static [&'static str],
}

impl BuiltinTemplate {
    pub fn build_doc(&self) -> BlockDoc {
        let mut blocks = Vec::new();
        for section in self.sections {
            blocks.push(Block::new(BlockKind::Heading2, *section));
            blocks.push(Block::new(BlockKind::Todo, ""));
        }
        BlockDoc { blocks }
    }
}

pub fn builtin_templates() -> Vec<BuiltinTemplate> {
    vec![
        BuiltinTemplate {
            id: "daily-planner",
            title: "Daily Planner",
            icon: "☀️",
            category: TemplateCategory::Planners,
            description: "Top 3 priorities, focus blocks, quick tasks, and evening reflection.",
            sections: &[
                "Top 3 Priorities",
                "Focus Blocks",
                "Quick Tasks",
                "Evening Reflection",
            ],
        },
        BuiltinTemplate {
            id: "weekly-planner",
            title: "Weekly Planner",
            icon: "📅",
            category: TemplateCategory::Planners,
            description: "Weekly goals, day-by-day plan, and Sunday review.",
            sections: &["Weekly Goals", "Day by Day", "Weekly Review"],
        },
        BuiltinTemplate {
            id: "monthly-planner",
            title: "Monthly Planner",
            icon: "🗓️",
            category: TemplateCategory::Planners,
            description: "Monthly theme, key milestones, dates, and retrospective.",
            sections: &[
                "Monthly Theme",
                "Key Milestones",
                "Important Dates",
                "Retrospective",
            ],
        },
        BuiltinTemplate {
            id: "personal-planner",
            title: "Personal Planner",
            icon: "🧭",
            category: TemplateCategory::Planners,
            description: "Solo priorities, daily routines, and personal errands.",
            sections: &["Focus Areas", "Daily Routines", "Errands & Admin"],
        },
        BuiltinTemplate {
            id: "project-tracker",
            title: "Project Plan",
            icon: "🚀",
            category: TemplateCategory::Productivity,
            description: "Scope, deliverables, milestones, risks, and launch checklist.",
            sections: &["Overview", "Deliverables", "Milestones", "Risks & Notes"],
        },
        BuiltinTemplate {
            id: "task-tracker",
            title: "Task Tracker",
            icon: "✅",
            category: TemplateCategory::Productivity,
            description: "High priority, in progress, blocked, and backlog tasks.",
            sections: &["High Priority", "In Progress", "Blocked", "Backlog"],
        },
        BuiltinTemplate {
            id: "content-planner",
            title: "Content Planner",
            icon: "✍️",
            category: TemplateCategory::Productivity,
            description: "Ideas, outline, draft checklist, and final proofread.",
            sections: &["Idea Bank", "Outline", "Draft Checklist"],
        },
        BuiltinTemplate {
            id: "habit-tracker",
            title: "Habit Tracker",
            icon: "🔥",
            category: TemplateCategory::Trackers,
            description: "Simple offline daily habit checklist and streak notes.",
            sections: &["Core Habits", "Weekly Reflection"],
        },
        BuiltinTemplate {
            id: "goal-tracker",
            title: "Goal Tracker",
            icon: "🎯",
            category: TemplateCategory::Trackers,
            description: "Outcome definition, motivation, milestones, and progress log.",
            sections: &[
                "Goal Outcome",
                "Why It Matters",
                "Milestones",
                "Progress Log",
            ],
        },
        BuiltinTemplate {
            id: "expense-tracker",
            title: "Expense Tracker",
            icon: "💰",
            category: TemplateCategory::Trackers,
            description: "Private local budget, fixed bills, and spending log.",
            sections: &["Monthly Budget", "Fixed Bills", "Spending Log"],
        },
        BuiltinTemplate {
            id: "reading-list",
            title: "Reading List",
            icon: "📚",
            category: TemplateCategory::Learning,
            description: "Currently reading, up next, finished, and favorite quotes.",
            sections: &[
                "Currently Reading",
                "Up Next",
                "Finished",
                "Favorite Quotes",
            ],
        },
        BuiltinTemplate {
            id: "book-tracker",
            title: "Book Notes",
            icon: "📖",
            category: TemplateCategory::Learning,
            description: "Single-book summary sheet with highlights and takeaways.",
            sections: &["Book Details", "Summary", "Highlights", "Takeaways"],
        },
        BuiltinTemplate {
            id: "study-notes",
            title: "Study Notes",
            icon: "🎓",
            category: TemplateCategory::Learning,
            description: "Concepts, detailed notes, review questions, and summary.",
            sections: &[
                "Topic & Source",
                "Key Concepts",
                "Review Questions",
                "Summary",
            ],
        },
        BuiltinTemplate {
            id: "course-notes",
            title: "Course Notes",
            icon: "🧠",
            category: TemplateCategory::Learning,
            description: "Modules, assignments, deadlines, and exam preparation.",
            sections: &["Course Overview", "Modules", "Assignments", "Resources"],
        },
        BuiltinTemplate {
            id: "research-notes",
            title: "Research Notes",
            icon: "🔬",
            category: TemplateCategory::Learning,
            description: "Research question, sources, findings, and synthesis.",
            sections: &["Question", "Sources", "Findings", "Open Questions"],
        },
        BuiltinTemplate {
            id: "personal-journal",
            title: "Personal Journal",
            icon: "🌿",
            category: TemplateCategory::Personal,
            description: "Mood check-in, gratitude, free writing, and intention.",
            sections: &[
                "Check-in",
                "Gratitude",
                "Free Writing",
                "Tomorrow Intention",
            ],
        },
        BuiltinTemplate {
            id: "travel-planner",
            title: "Travel Planner",
            icon: "🧳",
            category: TemplateCategory::Personal,
            description: "Trip itinerary, packing checklist, and places to visit.",
            sections: &["Trip Details", "Itinerary", "Packing Checklist", "Places"],
        },
        BuiltinTemplate {
            id: "knowledge-base",
            title: "Knowledge Base",
            icon: "🗂️",
            category: TemplateCategory::Knowledge,
            description: "Index hub for evergreen notes, references, and how-tos.",
            sections: &["Overview", "Core Topics", "Quick References"],
        },
        BuiltinTemplate {
            id: "second-brain",
            title: "Second Brain Hub",
            icon: "✨",
            category: TemplateCategory::Knowledge,
            description: "Projects, areas, resources, and capture inbox.",
            sections: &["Active Projects", "Areas", "Resources", "Inbox"],
        },
    ]
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomTemplate {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub category: String,
    pub description: String,
    pub markdown: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_templates_have_zero_meetings() {
        let list = builtin_templates();
        assert_eq!(list.len(), 19);
        for t in list {
            assert!(!t.title.to_lowercase().contains("meeting"));
            assert!(!t.build_doc().blocks.is_empty());
        }
    }
}

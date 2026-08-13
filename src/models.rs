use chrono::{DateTime, Local, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    High,
    #[default]
    Medium,
    Low,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Task {
    pub id: usize,
    pub title: String,
    pub completed: bool,
    #[serde(default)]
    pub priority: Priority,
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    #[serde(default)]
    pub category: Option<String>,
    pub created_at: DateTime<Local>,
    #[serde(default)]
    pub completed_at: Option<DateTime<Local>>,
}

impl Task {
    pub fn new(id: usize, title: String) -> Self {
        Self {
            id,
            title,
            completed: false,
            priority: Priority::Medium,
            due_date: None,
            category: None,
            created_at: Local::now(),
            completed_at: None,
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct TodoData {
    pub user_name: String,
    pub tasks: Vec<Task>,
}

impl TodoData {
    pub fn new(user_name: String) -> Self {
        Self {
            user_name,
            tasks: Vec::new(),
        }
    }
}

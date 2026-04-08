use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Inbox,
    Active,
    Waiting,
    Done,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Inbox => "inbox",
            TaskStatus::Active => "active",
            TaskStatus::Waiting => "waiting",
            TaskStatus::Done => "done",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "active" => TaskStatus::Active,
            "waiting" => TaskStatus::Waiting,
            "done" => TaskStatus::Done,
            _ => TaskStatus::Inbox,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureItem {
    pub id: i64,
    pub raw_text: String,
    pub created_at: String,
    pub processed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: i64,
    pub capture_id: Option<i64>,
    pub title: String,
    pub summary: String,
    pub priority: i64,
    pub urgency: i64,
    pub effort: i64,
    pub project: String,
    pub dependencies: String,
    pub suggested_next_action: String,
    pub status: TaskStatus,
    pub due_date: Option<String>,
    pub snoozed_until: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskUpsert {
    pub title: String,
    pub summary: String,
    pub priority: i64,
    pub urgency: i64,
    pub effort: i64,
    pub project: String,
    pub dependencies: String,
    pub suggested_next_action: String,
    pub due_date: Option<String>,
    pub status: TaskStatus,
}

impl TaskUpsert {
    pub fn fallback(raw_text: &str) -> Self {
        Self {
            title: raw_text
                .split_terminator(['.', '\n'])
                .next()
                .unwrap_or("Review capture")
                .chars()
                .take(72)
                .collect(),
            summary: raw_text.chars().take(240).collect(),
            priority: 3,
            urgency: 3,
            effort: 2,
            project: "General".to_string(),
            dependencies: String::new(),
            suggested_next_action: "Read capture and create the first concrete action item."
                .to_string(),
            due_date: None,
            status: TaskStatus::Inbox,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseResult {
    pub capture: CaptureItem,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeedResult {
    pub inserted_captures: i64,
    pub inserted_tasks: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskBreakdown {
    pub tasks: Vec<TaskUpsert>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskUpdateInput {
    pub title: String,
    pub summary: String,
    pub priority: i64,
    pub urgency: i64,
    pub effort: i64,
    pub project: String,
    pub dependencies: String,
    pub suggested_next_action: String,
    pub due_date: Option<String>,
    pub status: TaskStatus,
}

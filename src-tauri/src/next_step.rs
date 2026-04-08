use crate::models::{Task, TaskStatus};
use chrono::{DateTime, Utc};

pub fn select_next_step(tasks: &[Task]) -> Option<Task> {
    tasks
        .iter()
        .filter(|task| matches!(task.status, TaskStatus::Inbox | TaskStatus::Active))
        .filter(|task| {
            task.snoozed_until
                .as_ref()
                .and_then(|iso| DateTime::parse_from_rfc3339(iso).ok())
                .map(|dt| dt.with_timezone(&Utc) <= Utc::now())
                .unwrap_or(true)
        })
        .max_by_key(|task| score(task))
        .cloned()
}

fn score(task: &Task) -> i64 {
    let due_bonus = task
        .due_date
        .as_ref()
        .and_then(|iso| DateTime::parse_from_rfc3339(iso).ok())
        .map(|dt| {
            let hours = (dt.with_timezone(&Utc) - Utc::now()).num_hours();
            if hours <= 0 {
                4
            } else if hours < 24 {
                3
            } else if hours < 72 {
                2
            } else {
                0
            }
        })
        .unwrap_or(0);

    task.priority * 4 + task.urgency * 3 + due_bonus * 2 + (6 - task.effort) + partner_bonus(task)
}

fn partner_bonus(task: &Task) -> i64 {
    let searchable = format!(
        "{} {} {} {} {}",
        task.title, task.summary, task.project, task.dependencies, task.suggested_next_action
    )
    .to_ascii_lowercase();

    let partner_keywords = [
        "partner",
        "client",
        "customer",
        "vendor",
        "external",
        "prototype it",
        "availablerx",
    ];

    if partner_keywords
        .iter()
        .any(|keyword| searchable.contains(keyword))
    {
        50
    } else {
        0
    }
}

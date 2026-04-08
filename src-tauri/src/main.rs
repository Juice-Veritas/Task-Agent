#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;
mod models;
mod next_step;
mod openai;

use crate::db::Database;
use crate::models::{
    CaptureItem, ParseResult, SeedResult, Task, TaskBreakdown, TaskStatus, TaskUpdateInput,
    TaskUpsert,
};
use crate::openai::OpenAiService;
use chrono::{Duration, Utc};
use std::sync::Mutex;
use tauri::State;

struct AppState {
    db: Mutex<Database>,
    ai: OpenAiService,
}

#[tauri::command]
fn list_tasks(state: State<AppState>) -> Result<Vec<Task>, String> {
    let db = state
        .db
        .lock()
        .map_err(|_| "Database lock poisoned".to_string())?;
    db.list_tasks().map_err(|e| e.to_string())
}

#[tauri::command]
fn create_manual_task(
    state: State<AppState>,
    title: String,
    project: Option<String>,
    is_external: bool,
) -> Result<Task, String> {
    let db = state
        .db
        .lock()
        .map_err(|_| "Database lock poisoned".to_string())?;
    let task = TaskUpsert {
        title,
        summary: "Manually added task".to_string(),
        priority: if is_external { 5 } else { 3 },
        urgency: if is_external { 5 } else { 3 },
        effort: 2,
        project: project.unwrap_or_else(|| "General".to_string()),
        dependencies: String::new(),
        suggested_next_action: "Start this task with the first concrete 10-minute step."
            .to_string(),
        due_date: None,
        status: TaskStatus::Active,
    };
    db.insert_task(None, &task).map_err(|e| e.to_string())
}

#[tauri::command]
async fn capture_and_parse(
    state: State<'_, AppState>,
    raw_text: String,
) -> Result<ParseResult, String> {
    let ai_result = state.ai.parse_capture(&raw_text).await;

    let (capture, tasks) = {
        let db = state
            .db
            .lock()
            .map_err(|_| "Database lock poisoned".to_string())?;
        let capture = db.insert_capture(&raw_text).map_err(|e| e.to_string())?;

        let mut saved_tasks = Vec::new();
        let items = match ai_result {
            Ok(items) if !items.is_empty() => items,
            _ => vec![TaskUpsert::fallback(&raw_text)],
        };

        for item in items {
            let task = db
                .insert_task(Some(capture.id), &item)
                .map_err(|e| e.to_string())?;
            saved_tasks.push(task);
        }

        db.mark_capture_processed(capture.id)
            .map_err(|e| e.to_string())?;
        (capture, saved_tasks)
    };

    Ok(ParseResult { capture, tasks })
}

#[tauri::command]
fn update_task_details(
    state: State<AppState>,
    task_id: i64,
    input: TaskUpdateInput,
) -> Result<Task, String> {
    let db = state
        .db
        .lock()
        .map_err(|_| "Database lock poisoned".to_string())?;
    db.update_task_details(task_id, &input)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn update_task_status(
    state: State<AppState>,
    task_id: i64,
    status: TaskStatus,
) -> Result<Task, String> {
    let db = state
        .db
        .lock()
        .map_err(|_| "Database lock poisoned".to_string())?;
    db.update_task_status(task_id, status)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn snooze_task(state: State<AppState>, task_id: i64, until_iso: String) -> Result<Task, String> {
    let db = state
        .db
        .lock()
        .map_err(|_| "Database lock poisoned".to_string())?;
    db.snooze_task(task_id, &until_iso)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn break_down_task(state: State<'_, AppState>, task_id: i64) -> Result<Vec<Task>, String> {
    let source = {
        let db = state
            .db
            .lock()
            .map_err(|_| "Database lock poisoned".to_string())?;
        db.get_task(task_id).map_err(|e| e.to_string())?
    };

    let suggestions = match state.ai.break_down_task(&source).await {
        Ok(TaskBreakdown { tasks }) if !tasks.is_empty() => tasks,
        _ => vec![TaskUpsert {
            title: format!("Start: {}", source.title),
            summary: "Write the first concrete sub-step and execute it.".to_string(),
            priority: source.priority,
            urgency: source.urgency,
            effort: (source.effort / 2).max(1),
            project: source.project,
            dependencies: source.dependencies,
            suggested_next_action: "Open the artifact and complete the first 10-minute step."
                .to_string(),
            due_date: source.due_date,
            status: TaskStatus::Active,
        }],
    };

    let db = state
        .db
        .lock()
        .map_err(|_| "Database lock poisoned".to_string())?;
    let mut created = Vec::new();
    for item in suggestions {
        created.push(
            db.insert_task(source.capture_id, &item)
                .map_err(|e| e.to_string())?,
        );
    }
    Ok(created)
}

#[tauri::command]
fn get_next_step(state: State<AppState>) -> Result<Option<Task>, String> {
    let db = state
        .db
        .lock()
        .map_err(|_| "Database lock poisoned".to_string())?;
    let tasks = db.list_tasks().map_err(|e| e.to_string())?;
    Ok(next_step::select_next_step(&tasks))
}

#[tauri::command]
fn seed_sample_data(state: State<AppState>) -> Result<SeedResult, String> {
    let db = state
        .db
        .lock()
        .map_err(|_| "Database lock poisoned".to_string())?;
    let capture = db
        .insert_capture(
            "Team sync notes: finalize launch plan by Thursday, waiting on legal review, remind design for final banner assets.",
        )
        .map_err(|e| e.to_string())?;

    let now_due = (Utc::now() + Duration::hours(6)).to_rfc3339();
    let samples = vec![
        TaskUpsert {
            title: "Finalize launch plan draft".to_string(),
            summary: "Compile owner, timeline, and risk notes into one doc.".to_string(),
            priority: 5,
            urgency: 5,
            effort: 2,
            project: "Product Launch".to_string(),
            dependencies: "Need latest metrics from analytics".to_string(),
            suggested_next_action: "Open the launch planning doc and complete timeline section."
                .to_string(),
            due_date: Some(now_due),
            status: TaskStatus::Active,
        },
        TaskUpsert {
            title: "Ping legal on redlines".to_string(),
            summary: "Confirm if contract wording is approved.".to_string(),
            priority: 4,
            urgency: 3,
            effort: 1,
            project: "Vendor Contract".to_string(),
            dependencies: "Waiting on legal".to_string(),
            suggested_next_action: "Send follow-up email to legal with requested turnaround time."
                .to_string(),
            due_date: None,
            status: TaskStatus::Waiting,
        },
    ];

    for item in samples {
        db.insert_task(Some(capture.id), &item)
            .map_err(|e| e.to_string())?;
    }

    db.mark_capture_processed(capture.id)
        .map_err(|e| e.to_string())?;

    Ok(SeedResult {
        inserted_captures: 1,
        inserted_tasks: 2,
    })
}

fn main() {
    let database = Database::new("nextstep.db").expect("failed to initialize db");
    let ai = OpenAiService::from_env();

    tauri::Builder::default()
        .manage(AppState {
            db: Mutex::new(database),
            ai,
        })
        .invoke_handler(tauri::generate_handler![
            list_tasks,
            create_manual_task,
            capture_and_parse,
            update_task_details,
            update_task_status,
            snooze_task,
            break_down_task,
            get_next_step,
            seed_sample_data
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

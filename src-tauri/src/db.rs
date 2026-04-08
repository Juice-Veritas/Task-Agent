use crate::models::{CaptureItem, Task, TaskStatus, TaskUpdateInput, TaskUpsert};
use anyhow::Result;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            PRAGMA journal_mode=WAL;

            CREATE TABLE IF NOT EXISTS captures (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              raw_text TEXT NOT NULL,
              created_at TEXT NOT NULL,
              processed_at TEXT
            );

            CREATE TABLE IF NOT EXISTS tasks (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              capture_id INTEGER,
              title TEXT NOT NULL,
              summary TEXT NOT NULL,
              priority INTEGER NOT NULL,
              urgency INTEGER NOT NULL,
              effort INTEGER NOT NULL,
              project TEXT NOT NULL DEFAULT '',
              dependencies TEXT NOT NULL DEFAULT '',
              suggested_next_action TEXT NOT NULL DEFAULT '',
              status TEXT NOT NULL,
              due_date TEXT,
              snoozed_until TEXT,
              created_at TEXT NOT NULL,
              updated_at TEXT NOT NULL,
              FOREIGN KEY(capture_id) REFERENCES captures(id)
            );
            "#,
        )?;
        Ok(())
    }

    pub fn insert_capture(&self, raw_text: &str) -> Result<CaptureItem> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO captures (raw_text, created_at) VALUES (?1, ?2)",
            params![raw_text, now],
        )?;
        let id = self.conn.last_insert_rowid();
        Ok(CaptureItem {
            id,
            raw_text: raw_text.to_string(),
            created_at: now,
            processed_at: None,
        })
    }

    pub fn mark_capture_processed(&self, capture_id: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE captures SET processed_at = ?2 WHERE id = ?1",
            params![capture_id, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn insert_task(&self, capture_id: Option<i64>, task: &TaskUpsert) -> Result<Task> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            r#"
            INSERT INTO tasks (
              capture_id, title, summary, priority, urgency, effort, project,
              dependencies, suggested_next_action, status, due_date, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)
            "#,
            params![
                capture_id,
                task.title,
                task.summary,
                task.priority,
                task.urgency,
                task.effort,
                task.project,
                task.dependencies,
                task.suggested_next_action,
                task.status.as_str(),
                task.due_date,
                now
            ],
        )?;
        let id = self.conn.last_insert_rowid();
        self.get_task(id)
    }

    pub fn get_task(&self, id: i64) -> Result<Task> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, capture_id, title, summary, priority, urgency, effort, project,
                   dependencies, suggested_next_action, status, due_date, snoozed_until,
                   created_at, updated_at
            FROM tasks WHERE id = ?1
            "#,
        )?;

        let row = stmt.query_row(params![id], map_task_row).optional()?;
        row.ok_or_else(|| anyhow::anyhow!("Task not found"))
    }

    pub fn list_tasks(&self) -> Result<Vec<Task>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, capture_id, title, summary, priority, urgency, effort, project,
                   dependencies, suggested_next_action, status, due_date, snoozed_until,
                   created_at, updated_at
            FROM tasks
            ORDER BY created_at DESC
            "#,
        )?;
        let tasks = stmt
            .query_map([], map_task_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(tasks)
    }

    pub fn update_task_status(&self, task_id: i64, status: TaskStatus) -> Result<Task> {
        self.conn.execute(
            "UPDATE tasks SET status = ?2, updated_at = ?3 WHERE id = ?1",
            params![task_id, status.as_str(), Utc::now().to_rfc3339()],
        )?;
        self.get_task(task_id)
    }

    pub fn snooze_task(&self, task_id: i64, until_iso: &str) -> Result<Task> {
        self.conn.execute(
            "UPDATE tasks SET snoozed_until = ?2, updated_at = ?3 WHERE id = ?1",
            params![task_id, until_iso, Utc::now().to_rfc3339()],
        )?;
        self.get_task(task_id)
    }

    pub fn update_task_details(&self, task_id: i64, input: &TaskUpdateInput) -> Result<Task> {
        self.conn.execute(
            r#"
            UPDATE tasks
            SET title = ?2,
                summary = ?3,
                priority = ?4,
                urgency = ?5,
                effort = ?6,
                project = ?7,
                dependencies = ?8,
                suggested_next_action = ?9,
                due_date = ?10,
                status = ?11,
                updated_at = ?12
            WHERE id = ?1
            "#,
            params![
                task_id,
                input.title,
                input.summary,
                input.priority,
                input.urgency,
                input.effort,
                input.project,
                input.dependencies,
                input.suggested_next_action,
                input.due_date,
                input.status.as_str(),
                Utc::now().to_rfc3339(),
            ],
        )?;
        self.get_task(task_id)
    }
}

fn map_task_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Task> {
    let status_value: String = row.get(10)?;
    Ok(Task {
        id: row.get(0)?,
        capture_id: row.get(1)?,
        title: row.get(2)?,
        summary: row.get(3)?,
        priority: row.get(4)?,
        urgency: row.get(5)?,
        effort: row.get(6)?,
        project: row.get(7)?,
        dependencies: row.get(8)?,
        suggested_next_action: row.get(9)?,
        status: TaskStatus::from_str(&status_value),
        due_date: row.get(11)?,
        snoozed_until: row.get(12)?,
        created_at: row.get(13)?,
        updated_at: row.get(14)?,
    })
}

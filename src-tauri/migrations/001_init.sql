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

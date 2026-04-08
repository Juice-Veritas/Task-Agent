export type TaskStatus = 'inbox' | 'active' | 'waiting' | 'done';

export interface CaptureItem {
  id: number;
  rawText: string;
  createdAt: string;
  processedAt: string | null;
}

export interface Task {
  id: number;
  captureId: number | null;
  title: string;
  summary: string;
  priority: number;
  urgency: number;
  effort: number;
  project: string;
  dependencies: string;
  suggestedNextAction: string;
  status: TaskStatus;
  dueDate: string | null;
  snoozedUntil: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface ParseResult {
  capture: CaptureItem;
  tasks: Task[];
}

export interface SeedResult {
  insertedCaptures: number;
  insertedTasks: number;
}

export interface TaskUpdateInput {
  title: string;
  summary: string;
  priority: number;
  urgency: number;
  effort: number;
  project: string;
  dependencies: string;
  suggestedNextAction: string;
  dueDate: string | null;
  status: TaskStatus;
}

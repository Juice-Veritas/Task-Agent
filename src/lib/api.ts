import { invoke } from '@tauri-apps/api/core';
import type { ParseResult, SeedResult, Task, TaskStatus, TaskUpdateInput } from './types';

export const api = {
  listTasks: (): Promise<Task[]> => invoke('list_tasks'),
  parseCapture: (rawText: string): Promise<ParseResult> => invoke('capture_and_parse', { rawText }),
  createManualTask: (title: string, project: string | null, isExternal: boolean): Promise<Task> =>
    invoke('create_manual_task', { title, project, isExternal }),
  updateTaskDetails: (taskId: number, input: TaskUpdateInput): Promise<Task> =>
    invoke('update_task_details', { taskId, input }),
  updateTaskStatus: (taskId: number, status: TaskStatus): Promise<Task> =>
    invoke('update_task_status', { taskId, status }),
  snoozeTask: (taskId: number, untilIso: string): Promise<Task> =>
    invoke('snooze_task', { taskId, untilIso }),
  breakDownTask: (taskId: number): Promise<Task[]> => invoke('break_down_task', { taskId }),
  nextStep: (): Promise<Task | null> => invoke('get_next_step'),
  seedData: (): Promise<SeedResult> => invoke('seed_sample_data')
};

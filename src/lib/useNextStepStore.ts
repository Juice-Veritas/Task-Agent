import { useCallback, useEffect, useMemo, useState } from 'react';
import { api } from './api';
import type { Task, TaskStatus, TaskUpdateInput } from './types';

interface State {
  tasks: Task[];
  nextStep: Task | null;
  loading: boolean;
  error: string | null;
}

export const useNextStepStore = () => {
  const [state, setState] = useState<State>({
    tasks: [],
    nextStep: null,
    loading: false,
    error: null
  });

  const refresh = useCallback(async () => {
    setState((prev) => ({ ...prev, loading: true, error: null }));
    try {
      const [tasks, nextStep] = await Promise.all([api.listTasks(), api.nextStep()]);
      setState({ tasks, nextStep, loading: false, error: null });
    } catch (error) {
      const message = error instanceof Error ? error.message : 'Failed to load tasks';
      setState((prev) => ({ ...prev, loading: false, error: message }));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const capture = useCallback(async (rawText: string) => {
    await api.parseCapture(rawText);
    await refresh();
  }, [refresh]);

  const addManualTask = useCallback(async (title: string, project: string, isExternal: boolean) => {
    await api.createManualTask(title, project || null, isExternal);
    await refresh();
  }, [refresh]);

  const setStatus = useCallback(async (taskId: number, status: TaskStatus) => {
    await api.updateTaskStatus(taskId, status);
    await refresh();
  }, [refresh]);

  const updateTask = useCallback(async (taskId: number, input: TaskUpdateInput) => {
    await api.updateTaskDetails(taskId, input);
    await refresh();
  }, [refresh]);

  const snooze = useCallback(async (taskId: number, untilIso: string) => {
    await api.snoozeTask(taskId, untilIso);
    await refresh();
  }, [refresh]);

  const breakdown = useCallback(async (taskId: number) => {
    await api.breakDownTask(taskId);
    await refresh();
  }, [refresh]);

  const seed = useCallback(async () => {
    await api.seedData();
    await refresh();
  }, [refresh]);

  const grouped = useMemo(() => {
    const groupedTasks: Record<TaskStatus, Task[]> = { inbox: [], active: [], waiting: [], done: [] };
    for (const task of state.tasks) {
      groupedTasks[task.status].push(task);
    }
    return groupedTasks;
  }, [state.tasks]);

  return { ...state, grouped, refresh, capture, addManualTask, setStatus, updateTask, snooze, breakdown, seed };
};

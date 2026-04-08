import type { Task, TaskStatus, TaskUpdateInput } from '../lib/types';

interface TaskColumnProps {
  status: TaskStatus;
  tasks: Task[];
  onSetStatus: (id: number, status: TaskStatus) => Promise<void>;
  onUpdateTask: (id: number, input: TaskUpdateInput) => Promise<void>;
  onSnooze: (id: number, untilIso: string) => Promise<void>;
  onBreakdown: (id: number) => Promise<void>;
}

const labelMap: Record<TaskStatus, string> = {
  inbox: 'Inbox',
  active: 'Active',
  waiting: 'Waiting On',
  done: 'Done'
};

const flow: Record<TaskStatus, TaskStatus> = {
  inbox: 'active',
  active: 'waiting',
  waiting: 'done',
  done: 'active'
};

export const TaskColumn = ({ status, tasks, onSetStatus, onUpdateTask, onSnooze, onBreakdown }: TaskColumnProps) => (
  <section className="panel flex min-h-64 flex-col gap-3">
    <header className="flex items-center justify-between">
      <h3 className="font-semibold">{labelMap[status]}</h3>
      <span className="text-xs text-muted">{tasks.length}</span>
    </header>
    <div className="flex flex-col gap-2">
      {tasks.length === 0 ? (
        <p className="text-sm text-muted">No tasks.</p>
      ) : (
        tasks.map((task) => (
          <article key={task.id} className="rounded-lg border border-border p-2 text-sm">
            <h4 className="font-medium">{task.title}</h4>
            <p className="text-xs text-muted">{task.project || 'General'} • P{task.priority} U{task.urgency}</p>
            <p className="mt-1 text-xs text-muted">{task.summary}</p>
            <div className="mt-2 flex flex-wrap gap-1">
              <button className="button-secondary !px-2 !py-1 text-xs" onClick={() => void onSetStatus(task.id, flow[status])}>
                Move to {flow[status]}
              </button>
              <button className="button-secondary !px-2 !py-1 text-xs" onClick={() => void onSetStatus(task.id, 'done')}>
                Mark done
              </button>
              <button
                className="button-secondary !px-2 !py-1 text-xs"
                onClick={() => {
                  const title = prompt('Update task title', task.title);
                  if (title === null) return;
                  const summary = prompt('Update task summary', task.summary) ?? task.summary;
                  void onUpdateTask(task.id, {
                    title,
                    summary,
                    priority: task.priority,
                    urgency: task.urgency,
                    effort: task.effort,
                    project: task.project,
                    dependencies: task.dependencies,
                    suggestedNextAction: task.suggestedNextAction,
                    dueDate: task.dueDate,
                    status: task.status
                  });
                }}
              >
                Edit
              </button>
              <button
                className="button-secondary !px-2 !py-1 text-xs"
                onClick={() => void onSnooze(task.id, new Date(Date.now() + 1000 * 60 * 60 * 4).toISOString())}
              >
                Snooze 4h
              </button>
              <button className="button-secondary !px-2 !py-1 text-xs" onClick={() => void onBreakdown(task.id)}>
                Break down with AI
              </button>
            </div>
          </article>
        ))
      )}
    </div>
  </section>
);

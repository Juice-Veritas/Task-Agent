import type { Task } from '../lib/types';

interface NextStepCardProps {
  task: Task | null;
}

export const NextStepCard = ({ task }: NextStepCardProps) => (
  <section className="panel">
    <h2 className="text-lg font-semibold">Next Step</h2>
    {!task ? (
      <p className="mt-3 text-sm text-muted">No recommended next action yet. Capture something to start.</p>
    ) : (
      <div className="mt-3 space-y-2">
        <p className="text-xs text-muted uppercase tracking-wider">Do this now</p>
        <h3 className="text-xl font-semibold">{task.title}</h3>
        <p className="text-sm text-muted">{task.suggestedNextAction || task.summary}</p>
        <p className="text-xs text-muted">
          {task.project || 'General'} • Priority {task.priority} • Urgency {task.urgency} • Effort {task.effort}
        </p>
      </div>
    )}
  </section>
);

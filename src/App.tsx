import { CapturePanel } from './components/CapturePanel';
import { NextStepCard } from './components/NextStepCard';
import { TaskColumn } from './components/TaskColumn';
import { useNextStepStore } from './lib/useNextStepStore';

export const App = () => {
  const { grouped, nextStep, loading, error, capture, addManualTask, setStatus, updateTask, snooze, breakdown, seed } =
    useNextStepStore();

  return (
    <main className="min-h-screen bg-bg p-4 text-text">
      <header className="mb-4 flex items-end justify-between">
        <div>
          <h1 className="text-2xl font-bold">NextStep</h1>
          <p className="text-sm text-muted">Your calm work sidekick.</p>
        </div>
        {loading ? <p className="text-xs text-muted">Syncing...</p> : null}
      </header>

      {error ? <p className="mb-3 rounded-lg border border-red-400/40 bg-red-500/10 p-2 text-sm text-red-200">{error}</p> : null}

      <section className="grid grid-cols-1 gap-4 xl:grid-cols-[1.2fr_2fr_1fr]">
        <CapturePanel onCapture={capture} onAddManualTask={addManualTask} onSeed={seed} busy={loading} />

        <div className="grid grid-cols-1 gap-3 lg:grid-cols-2">
          <TaskColumn status="inbox" tasks={grouped.inbox} onSetStatus={setStatus} onUpdateTask={updateTask} onSnooze={snooze} onBreakdown={breakdown} />
          <TaskColumn status="active" tasks={grouped.active} onSetStatus={setStatus} onUpdateTask={updateTask} onSnooze={snooze} onBreakdown={breakdown} />
          <TaskColumn status="waiting" tasks={grouped.waiting} onSetStatus={setStatus} onUpdateTask={updateTask} onSnooze={snooze} onBreakdown={breakdown} />
          <TaskColumn status="done" tasks={grouped.done} onSetStatus={setStatus} onUpdateTask={updateTask} onSnooze={snooze} onBreakdown={breakdown} />
        </div>

        <NextStepCard task={nextStep} />
      </section>
    </main>
  );
};

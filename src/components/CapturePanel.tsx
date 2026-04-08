import { FormEvent, useState } from 'react';

interface CapturePanelProps {
  onCapture: (text: string) => Promise<void>;
  onAddManualTask: (title: string, project: string, isExternal: boolean) => Promise<void>;
  onSeed: () => Promise<void>;
  busy: boolean;
}

export const CapturePanel = ({ onCapture, onAddManualTask, onSeed, busy }: CapturePanelProps) => {
  const [text, setText] = useState('');
  const [manualTitle, setManualTitle] = useState('');
  const [manualProject, setManualProject] = useState('');
  const [manualExternal, setManualExternal] = useState(false);

  const handleSubmit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const value = text.trim();
    if (!value) return;
    await onCapture(value);
    setText('');
  };

  const handleManualAdd = async () => {
    const title = manualTitle.trim();
    if (!title) return;
    await onAddManualTask(title, manualProject.trim(), manualExternal);
    setManualTitle('');
    setManualProject('');
    setManualExternal(false);
  };

  return (
    <section className="panel flex flex-col gap-3">
      <h2 className="text-lg font-semibold">Quick Capture</h2>
      <p className="text-sm text-muted">Paste messy notes, email threads, and action items.</p>
      <form onSubmit={handleSubmit} className="flex flex-col gap-3">
        <textarea
          value={text}
          onChange={(event) => setText(event.target.value)}
          placeholder="Example: Follow up with finance on Q3 budget, prep slides by Friday, waiting on legal redlines..."
          className="h-52 rounded-lg border border-border bg-bg p-3 text-sm focus:outline-none focus:ring-2 focus:ring-accent"
        />
        <div className="flex gap-2">
          <button type="submit" disabled={busy} className="button-primary disabled:opacity-50">
            Process with AI
          </button>
          <button type="button" onClick={() => void onSeed()} disabled={busy} className="button-secondary">
            Seed sample data
          </button>
        </div>
      </form>
      <div className="mt-2 space-y-2 border-t border-border pt-3">
        <h3 className="text-sm font-medium">Add task manually</h3>
        <input
          value={manualTitle}
          onChange={(event) => setManualTitle(event.target.value)}
          placeholder="Task title"
          className="w-full rounded-lg border border-border bg-bg p-2 text-sm"
        />
        <input
          value={manualProject}
          onChange={(event) => setManualProject(event.target.value)}
          placeholder="Project (optional)"
          className="w-full rounded-lg border border-border bg-bg p-2 text-sm"
        />
        <label className="flex items-center gap-2 text-xs text-muted">
          <input type="checkbox" checked={manualExternal} onChange={(event) => setManualExternal(event.target.checked)} />
          External / partner ticket
        </label>
        <button type="button" onClick={() => void handleManualAdd()} disabled={busy} className="button-secondary">
          Add manual task
        </button>
      </div>
    </section>
  );
};

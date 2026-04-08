# NextStep (MVP)

Windows-first desktop productivity sidekick built with **Tauri + React + TypeScript + Tailwind + SQLite**.

## What this MVP does

- Quick capture for messy work input
- OpenAI Responses API task extraction (JSON structured)
- Local SQLite storage for captures + tasks
- Status lanes: inbox, active, waiting, done
- Manual add + edit + mark-done task controls
- Next-step recommendation engine (single best task)
- Partner/client/customer/vendor urgency boosting in next-step scoring
- Actions: mark status, snooze, AI breakdown
- Seed sample data for immediate testing

## Architecture

### Frontend (React/TypeScript)

- `src/components`: presentational UI (capture, task columns, next step card)
- `src/lib/types.ts`: strict shared types
- `src/lib/api.ts`: Tauri invoke client
- `src/lib/useNextStepStore.ts`: state + async workflows

### Backend (Tauri/Rust)

- `src-tauri/src/db.rs`: SQLite schema + repositories
- `src-tauri/src/openai.rs`: OpenAI Responses API integration
- `src-tauri/src/next_step.rs`: prioritization and next-step scoring
- `src-tauri/src/main.rs`: command handlers and app wiring

## Setup (Windows)

1. Install prerequisites:
   - Node.js 20+
   - Rust (stable) via rustup
   - Visual Studio Build Tools (MSVC C++ workload)
   - WebView2 Runtime

2. Install dependencies:

```bash
npm install
```

3. Configure API key (optional but recommended):

```bash
copy .env.example .env
# then edit .env and set OPENAI_API_KEY
```

4. Run desktop app:

```bash
npm run tauri dev
```

If `OPENAI_API_KEY` is missing, capture still works with a deterministic fallback parser.

## MVP notes

- Data is local in `nextstep.db`.
- No cloud sync/auth integrations in v1.
- Always-on-top is left disabled by default for calmer usage; can be toggled in `src-tauri/tauri.conf.json`.

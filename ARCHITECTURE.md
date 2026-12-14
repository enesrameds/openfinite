# OpenFinite Architecture

OpenFinite is a Tauri 2 desktop dashboard for discovering and classifying the OpenCode Go model
catalog. It is built as a native Windows application with a Rust backend and a React/TypeScript UI;
the UI is bundled into the executable and needs no Node.js server at runtime.

## Data sources

| Source | URL | Role |
| --- | --- | --- |
| Models endpoint | `https://opencode.ai/inference/go/v1/models` | Primary catalog: IDs, names, pricing, context limits, per-plan Go allowances, region flag, training/ZDR flags |
| Console Go page | `https://opencode.ai/console/go` | Publicly rendered limits table: explicit `∞` allowances, monthly USD limits, limited-time / limited-region notes, request estimates |
| Go documentation | `https://opencode.ai/docs/console/go.md` | Free / limited-time statements, daily free-model limits, plan and privacy context |

Only public pages are read. OpenFinite never sends account credentials, never bypasses access
controls, and never calls authenticated usage endpoints. Missing information stays `Unknown`.

## Rust backend

```
src-tauri/src/
  models/        Normalized, serializable domain types and settings
  parser/        Models JSON, Console HTML and docs Markdown parsers
  classifier/    Independent pricing / usage / availability / campaign rules
  services/      HTTP acquisition, merge, change detection, sync, scheduler
  storage/       redb embedded store, versioned migrations and repositories
  notifications/ Native notification policy
  commands/      Tauri command surface
  state.rs       Shared application state
  lib.rs         Tauri setup, tray, window lifecycle
```

### Classification rules

Each property is evaluated independently:

- **Pricing**: both input and output prices are zero -> `Free`; any positive known price ->
  `Paid`; otherwise `Unknown`.
- **Usage**: `Unlimited` only with explicit source evidence (`∞` in the Console limits table or an
  explicit unlimited statement). Numeric Go allowances, or the documented daily free-model request
  cap, -> `Limited`. No evidence -> `Unknown`. Free pricing is never used as proof of unlimited
  usage.
- **Availability**: a limited-region flag/note -> `RegionRestricted`; a limited-time offer ->
  `Temporary`; otherwise known catalog data -> `Available`; no evidence -> `Unknown`.
- **Campaign**: explicit limited-time notes/statements -> `LimitedTime`; explicit permanent
  statements -> `Permanent`; otherwise `Unknown`. Absence of a note is never treated as permanent.

The classifier accepts a provider-neutral input, so future providers can add their own evidence
without changing the UI.

## Persistence

A pure-Rust `redb` embedded database lives in the Tauri app-data directory. Versioned migrations
track a schema version in the metadata table. Stored data:

- latest complete snapshot and a bounded snapshot history
- detected change records
- raw per-source cache with timestamps and status
- user settings
- last sync result metadata

A failed or malformed fetch never replaces a valid snapshot. Offline startup reads the latest
snapshot synchronously before any network work.

## Synchronization

1. Fetch the models endpoint with a 20 s timeout and bounded retries/backoff.
2. On failure, keep the last valid snapshot and report stale source health.
3. On success, fetch Console and docs concurrently; each optional source falls back to its last
   valid cache independently.
4. Validate and normalize the payloads. Reject empty or implausibly incomplete datasets.
5. Merge, classify, diff against the previous snapshot, persist atomically, and notify.
6. Repeat on the configured interval (30 minutes by default) and on manual request.

A single-flight guard prevents duplicate requests. Progress is emitted as Tauri events, so the UI
stays responsive.

## Frontend

React + TypeScript + Vite + Tailwind CSS 4 + Lucide icons, with Zustand for UI state. Pages:
Overview, Unlimited, Free, All Models, Changes, Settings. A details drawer shows metadata, source
evidence and per-model history. All values come from the backend; the UI contains no model list.

## Desktop integration

- Native decorated Windows window with a minimum size.
- Frameless, semi-transparent desktop widget that stays below normal windows, with a draggable
  header, corner snapping, position locking, edge resizing and a compact live summary. A desktop
  watcher restores it after Show Desktop (Win+D).
- System tray with Show, Toggle widget, Sync Now and Quit.
- Optional close/minimize to tray.
- Optional launch at startup through the Tauri autostart plugin.
- Native notifications for selected change categories.
- Explicit shutdown path from the tray.

## Testing

Rust tests cover models parsing, missing fields, invalid payloads, classification (unlimited vs
free, region restrictions, temporary offers), change detection, snapshot recovery, offline startup
and storage migrations. Fixtures are trimmed from real source responses captured during
development.

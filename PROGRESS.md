# Kanban Board — Progress Notes

Last updated: 2026-04-05

---

## Phase 1 — Core (DONE)

- [x] Rust/Axum backend with SQLite (`data/kanban.db`)
- [x] Auth: register, login, JWT middleware
- [x] Boards CRUD + board members
- [x] Lists CRUD (position-based ordering)
- [x] Cards CRUD + file attachments (uploads/ dir)
- [x] Checklists + checklist items
- [x] Comments
- [x] Card labels
- [x] WebSocket rooms per board (real-time card create/move)
- [x] SvelteKit frontend with dark theme
- [x] Login/Register pages

---

## Phase 2 — Fixes + New Features (DONE)

### Bug Fixes

- [x] **Drag & Drop**: `svelte-dnd-action` was incompatible with Svelte 5. Replaced entirely
  with **SortableJS** via a custom Svelte action (`src/lib/sortable.ts`).
  Cards can now be dragged between lists and lists can be reordered.

- [x] **CardModal not opening**: Rewritten as a right-side panel (`CardPanel.svelte`).
  The old `CardModal.svelte` used a centered overlay and had `$effect` issues.
  The new panel uses proper `$effect` with explicit `cardId` dependency.

- [x] **SQLite "unable to open database"**: Added `create_if_missing(true)` to
  `SqliteConnectOptions` in `backend/src/db.rs`. DB file is now auto-created.

- [x] **`.env` path mismatch**: Root `.env` uses `sqlite:data/kanban.db` (relative to
  project root where `cargo run` is typically invoked).

- [x] **Duplicate card on drag**: Fixed two issues causing ghost cards to duplicate when dragged.
  1. **WebSocket Echo**: Added a `pendingMoves: Set<string>` to suppress the WS event for drags performed locally.
  2. **SortableJS DOM Conflict**: SortableJS physically moved DOM nodes, breaking Svelte 5's reactivity model and leaving ghost cards. Fixed by storing `nextSibling` in `onStart` and reverting the physical DOM mutation in `sortable.ts` before letting Svelte apply the atomic state update.

- [x] **Cross-board move had no visual feedback**: `executeCrossBoardMove` silently failed
  on errors (no try/catch). Added error handling, loading state on button, and a
  status message (success ✅ / error ❌) in the dialog.

- [x] **Link in lampiran redirects to localhost**: URLs saved without `https://` prefix
  (e.g. `google.com`) were treated as relative paths by the browser. Added `normalizeUrl()`
  helper that prepends `https://` if the URL doesn't start with `http`.

- [x] **Link tidak bisa diedit**: Added inline edit UI (✏ button per link row) in
  `CardPanel.svelte` and a new `PATCH /api/card-links/:id` backend endpoint
  (`update_link` in `cards.rs`).

### New Fields on Cards (migration 002_phase2.sql)

- [x] `priority` — urgent / high / medium / low (default: medium)
- [x] `progress` — not_started / in_progress / completed (default: not_started)
- [x] `start_date` — ISO date string

### New Features

- [x] **Dark theme UI** (`frontend/src/app.css`) — full CSS variable system
  (`--bg-primary`, `--bg-secondary`, `--accent`, `--priority-*`, etc.)

- [x] **Left sidebar layout** (`+layout.svelte`) — Home, My Tasks (with overdue badge),
  All Boards, Logout. Auth pages render without sidebar.

- [x] **Planner-style board view** (`routes/boards/[id]/+page.svelte`):
  - Column headers: UPPERCASE name + card count
  - "Add task" button at top of each column
  - Priority color bar on left of each card
  - Due date badge (red if overdue)
  - Progress dot indicator

- [x] **CardPanel** (`src/lib/components/CardPanel.svelte`) — right-side slide-in panel:
  - Priority dropdown (Urgent/High/Medium/Low)
  - Progress/Status dropdown
  - Start Date + Due Date fields
  - Description (click to edit)
  - Checklists with progress bar
  - File attachments (upload/download/delete)
  - Comments

- [x] **My Tasks page** (`routes/tasks/+page.svelte`):
  - Shows all cards assigned to current user across all boards
  - Filter tabs: Semua | Terlambat | Due Hari Ini | Selesai
  - Grouped by board
  - Click task → opens CardPanel

- [x] **Search** (`src/lib/components/SearchBar.svelte`):
  - Debounced 300ms input in top bar
  - Dropdown with results (card title + board/list breadcrumb)
  - Click → navigate to board

- [x] **Overdue badge** in sidebar My Tasks link — loads count from `/api/me/tasks`

### Backend Endpoints Added

- [x] `GET /api/me/tasks` — all cards assigned to current user
- [x] `GET /api/search?q=<query>` — search cards by title/description
- [x] `POST /api/boards/:id/gsheet/link` — link Google Sheet + service account
- [x] `GET /api/boards/:id/gsheet/preview` — preview KPI data
- [x] `POST /api/boards/:id/gsheet/sync` — write KPI data to Google Sheets

---

## Phase 3 — Member Management & Stability (IN PROGRESS)

### Features & Fixes
- [x] **Board Member Management UI**: Created `BoardMembers.svelte` modal.
  - [x] List all members with roles.
  - [x] Add member via email (Admin only).
  - [x] Remove member from board (Admin only, cannot remove owner).
- [x] **Card Assignment API**: Added backend endpoints for assigning/unassigning user to card.
- [x] **Infinite Loading Fixes**:
  - [x] **Auth Store Bug**: Fixed `store_invalid_shape` error where `$auth.user` was used on a non-store object. Refactored to destructure `user` store from the `auth` object.
  - [x] **WebSocket Race Condition**: Fixed `createBoardSocket` undefined error by resolving circular imports and redundant `init()` calls in `+page.svelte`.
  - [x] **API Client sync**: Fixed `api.addMember` type signature mismatch.

### Completed
- [x] Card member assignment UI — popup dropdown in `CardPanel.svelte` (＋ button next to avatars).
- [x] Label management UI — label picker popup in `CardPanel.svelte` (🏷 Label button).
- [x] Google Sheets KPI UI — `GSheetPanel.svelte` modal (📊 KPI button in board topbar).

---

## Known Limitations / TODO

- [x] Google Sheets KPI UI (`GSheetPanel.svelte`) — board topbar 📊 KPI button
- [x] Toast notifications for overdue cards (backend data ready, UI integrated in +layout)
- [x] Board background, image, and icon (Customization via UI settings modal, applied `004_board_icons.sql`)
- [x] Board member management UI (`BoardMembers.svelte` modal, topbar 👥 button)
- [x] Label management UI (🏷 Label popup in CardPanel)
- [x] Card member assignment UI (＋ popup in CardPanel)

---

## Running the App

```bash
# Backend (from project root)
cargo run --manifest-path backend/Cargo.toml

# Frontend (from project root)
npm run dev --prefix frontend
```

Backend: http://localhost:3000
Frontend: http://localhost:5173

---

## File Structure

```
Kanban Board/
├── backend/
│   ├── src/
│   │   ├── main.rs          # Axum router
│   │   ├── db.rs            # SQLite pool setup
│   │   ├── middleware/
│   │   │   └── auth.rs      # JWT extractor
│   │   └── api/
│   │       ├── auth.rs      # register, login, me
│   │       ├── boards.rs    # boards CRUD + members
│   │       ├── lists.rs     # lists CRUD
│   │       ├── cards.rs     # cards CRUD + assignment
│   │       ├── search.rs    # full-text search
│   │       └── gsheets.rs   # Google Sheets KPI sync
├── frontend/
│   └── src/
│       ├── app.css          # Dark theme CSS variables
│       ├── routes/
│       │   ├── +layout.svelte      # Sidebar + top bar
│       │   └── boards/[id]/+page.svelte  # Main board logic
│       └── lib/
│           ├── api.ts          # API Client
│           ├── auth.ts         # Auth store
│           ├── ws.ts           # WebSocket client
│           ├── sortable.ts     # SortableJS Svelte action
│           └── components/
│               ├── BoardMembers.svelte # Member modal
│               └── CardPanel.svelte    # Card details
└── ...
```

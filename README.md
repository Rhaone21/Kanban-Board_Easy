# Kanban Board

Aplikasi manajemen tugas berbasis board — mirip Trello / Microsoft Planner, tapi self-hosted dan gratis.

Dibangun dengan **Rust + Axum** (backend) dan **SvelteKit 5** (frontend), pakai **SQLite** sebagai database.

---

## Tampilan

- Dark theme ala Microsoft Planner
- Sidebar kiri: Home, My Tasks, All Boards
- Board dengan kolom drag-and-drop
- Card detail panel (priority, status, tanggal, checklist, lampiran, komentar)

---

## Fitur

| Fitur | Keterangan |
|-------|------------|
| Auth | Register & login dengan JWT |
| Boards | Buat board dengan warna, icon, dan background |
| Lists & Cards | Drag-and-drop antar kolom, posisi tersimpan otomatis |
| Card Detail | Priority, progress, tanggal mulai & tenggat, deskripsi |
| Checklist | Sub-task dengan progress bar |
| Lampiran | Upload file & simpan link URL |
| Komentar | Komentar dengan @mention anggota |
| My Tasks | Lihat semua card yang ditugaskan ke kamu lintas board |
| Search | Cari card & board secara real-time |
| Anggota | Undang anggota ke board, tugaskan ke card |
| Label | Buat label warna, pasang ke card |
| Cross-board Move | Pindah card ke board lain via dialog |
| Google Sheets KPI | Sync data progress card ke Google Spreadsheet |
| Real-time | Update otomatis via WebSocket saat ada perubahan |

---

## Cara Menjalankan

### Prasyarat

- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) v18+
- Git

### 1. Clone repo

```bash
git clone https://github.com/Rhaone21/Kanban-Board_Easy.git
cd Kanban-Board_Easy
```

### 2. Setup konfigurasi

Salin file contoh dan isi sesuai kebutuhan:

```bash
cp .env.example backend/.env
```

Buka `backend/.env` dan ganti `JWT_SECRET`:

```env
DATABASE_URL=sqlite:../data/kanban.db
JWT_SECRET=isi-dengan-string-acak-yang-panjang
UPLOAD_DIR=../uploads
PORT=3000
FRONTEND_URL=http://localhost:5173
```

Buat juga file `frontend/.env.local`:

```env
VITE_API_URL=http://localhost:3000
VITE_WS_URL=ws://localhost:3000
```

### 3. Install dependensi frontend

```bash
cd frontend
npm install
cd ..
```

### 4. Jalankan

**Cara cepat (Windows)** — double-click file `start.bat` di root folder.

Atau jalankan manual di dua terminal terpisah:

```bash
# Terminal 1 — Backend
cd backend
cargo run --release

# Terminal 2 — Frontend
cd frontend
npm run dev
```

Buka browser ke **http://localhost:5173**

---

## Struktur Folder

```
Kanban-Board_Easy/
├── backend/
│   ├── src/
│   │   ├── main.rs              # Router Axum
│   │   ├── api/                 # Handler endpoint
│   │   │   ├── auth.rs          # Register & login
│   │   │   ├── boards.rs        # Board & anggota
│   │   │   ├── lists.rs         # List/kolom
│   │   │   ├── cards.rs         # Card & assignment
│   │   │   ├── attachments.rs   # Upload file
│   │   │   ├── checklists.rs    # Checklist & item
│   │   │   ├── comments.rs      # Komentar
│   │   │   ├── labels.rs        # Label warna
│   │   │   ├── search.rs        # Full-text search
│   │   │   └── gsheets.rs       # Google Sheets KPI
│   │   └── middleware/auth.rs   # JWT middleware
│   └── migrations/              # SQL schema
├── frontend/
│   └── src/
│       ├── routes/
│       │   ├── +layout.svelte          # Sidebar layout
│       │   ├── boards/+page.svelte     # Daftar board
│       │   ├── boards/[id]/+page.svelte # Board view
│       │   └── tasks/+page.svelte      # My Tasks
│       └── lib/
│           ├── api.ts                  # API client
│           ├── components/
│           │   ├── CardPanel.svelte    # Detail card
│           │   ├── BoardMembers.svelte # Manajemen anggota
│           │   └── GSheetPanel.svelte  # Google Sheets KPI
│           └── sortable.ts            # SortableJS action
├── start.bat        # One-click run (Windows)
├── .env.example     # Contoh konfigurasi
└── docker-compose.yml
```

---

## Google Sheets KPI (Opsional)

Untuk sync data progress card ke Google Spreadsheet:

1. Buat project di [Google Cloud Console](https://console.cloud.google.com/)
2. Aktifkan **Google Sheets API**
3. Buat **Service Account** dan download file JSON key-nya
4. Share spreadsheet kamu ke email service account (sebagai Editor)
5. Di board, klik tombol **📊 KPI** → isi Sheet ID → paste isi JSON key → klik Hubungkan
6. Klik **⟳ Sync ke Sheet** untuk mulai sinkronisasi

---

## Tech Stack

| Bagian | Teknologi |
|--------|-----------|
| Backend | Rust, Axum 0.7, SQLx, SQLite |
| Frontend | SvelteKit 5, TypeScript, SortableJS |
| Auth | JWT (jsonwebtoken) |
| Real-time | WebSocket (tokio-tungstenite) |
| File upload | Multipart form (axum-multipart) |

---

## Lisensi

MIT

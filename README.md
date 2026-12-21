# Local-First RAG Engine (Rust + Vue)

**Local-First RAG Engine** adalah aplikasi pencarian semantik dan tanya jawab berbasis dokumen (*Retrieval-Augmented Generation*) yang berjalan secara lokal dengan privasi penuh. Mesin *ingestion*, *chunking*, *embedding*, dan pencarian vektor dibangun menggunakan **Rust**, sementara antarmuka pengguna yang reaktif dan *citation inspector* dibangun menggunakan **Vue 3 + TypeScript**.

---

## Fitur Utama

* **Local Document Ingestion:** Memindai dan mengindeks file lokal (`.md`, `.txt`, `.pdf`) secara inkremental berbasis *checksum* file.
* **Smart Chunking:** Pemecahan teks berbasis batas paragraf/token dengan *overlap* yang dapat dikonfigurasi.
* **Local Embedding & Vector Search:** Menghasilkan vektor *embedding* secara lokal dan melakukan pencarian kemiripan (*Top-K Cosine Similarity*) tanpa mengirim dokumen mentah ke pihak ketiga.
* **Streaming RAG Chat:** Jawaban AI ditampilkan secara *real-time* (*token streaming*) lengkap dengan daftar kutipan sumber.
* **Chunk Inspector (Observability):** Memeriksa potongan teks asli (*chunk*), skor kemiripan, dan asal dokumen dari setiap jawaban untuk mengevaluasi kualitas *retrieval*.

---

## Arsitektur Monorepo

Proyek ini disusun dalam struktur **monorepo** dengan pemisahan antara *core AI library*, *transport layer*, dan *frontend UI*:

```text
local-rag-engine/
├── crates/
│   └── rag-core/          # Library inti Rust: parser, chunker, embedder, & vector search
├── server/                # Binary backend (Axum HTTP/SSE) atau bridge Tauri
├── web/                   # Aplikasi frontend Vue 3 + Vite + TypeScript
├── schemas/               # Kontrak tipe data bersama (Rust structs <-> TS interfaces)
├── PRD.md                 # Product Requirements Document
└── README.md
```

### Alur Data Sistem

```text
[Vue 3 Web UI] ──(HTTP / SSE)──► [Rust Server (Axum)]
                                        │
                                        ▼
                                 [rag-core Crate]
                         ┌──────────────┴──────────────┐
                         ▼                             ▼
              [Ingestion Pipeline]          [Retrieval Pipeline]
           Loader ─► Chunker ─► Embedder     Query Embed ─► Top-K Search
                         │                             │
                         └──────► [SQLite + Vector Index] ◄─────┘
```

---

## Tech Stack

### Backend & AI Core (Rust)
* **Runtime & Web:** `tokio`, `axum`, `serde`, `serde_json`
* **Tokenization & Embedding:** `tokenizers`, `ort` (ONNX Runtime) / `candle-core`
* **Storage & Vector Index:** `rusqlite` / `sqlx` + *local vector index* (HNSW / *cosine similarity*)

### Frontend (Vue)
* **Framework:** Vue 3 (`<script setup>`), TypeScript, Vite
* **State & Styling:** Composables (`useRagEngine`, `useDocuments`), Tailwind CSS

---

## Prasyarat & Instalasi Lokal

### 1. Prasyarat
* **Rust Toolchain** terbaru (`rustup`, `cargo`)
* **Node.js** (v20+) dan `pnpm` / `npm`
* Model *embedding* lokal (misalnya format ONNX/Safetensors seperti `all-MiniLM-L6-v2` atau `bge-small-en-v1.5`) serta *endpoint* LLM lokal (seperti Ollama / llama.cpp) atau API yang kompatibel.

### 2. Menjalankan Backend (Rust)

```bash
# Masuk ke direktori root monorepo
cd local-rag-engine

# Salin konfigurasi environment
cp .env.example .env

# Jalankan server backend
cargo run -p server
```

### 3. Menjalankan Frontend (Vue)

```bash
# Masuk ke direktori web
cd web

# Instal dependensi
npm install

# Jalankan development server
npm run dev
```

Buka `http://localhost:5173` di *browser* untuk mulai mengunggah dokumen dan melakukan pencarian semantik.

---

## Roadmap Pengembangan

* [x] **Fase 1 (MVP):** *Ingestion* file `.md`/`.txt`, *chunking*, *embedding* lokal, dan pencarian vektor *Top-K*.
* [x] **Fase 2 (Chat & Streaming):** Integrasi *streaming* jawaban LLM + tampilan kartu sitasi di Vue.
* [ ] **Fase 3 (Observability):** *Chunk Inspector Modal*, visualisasi skor kemiripan, dan filter koleksi dokumen.
* [ ] **Fase 4 (Advanced Retrieval):** Dukungan PDF kompleks, *hybrid search* (BM25 + Vector), dan *reranking*.

---

## Lisensi

Dirilis di bawah lisensi MIT. Silakan gunakan dan modifikasi untuk keperluan pembelajaran maupun portofolio rekayasa perangkat lunak dan AI.
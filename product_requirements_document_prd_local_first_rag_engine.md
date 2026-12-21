# Product Requirements Document (PRD)
## Nama Produk: Local-First RAG Engine
**Versi:** 1.0 (MVP)  
**Target Pengguna:** Software Engineer, AI Engineer, Peneliti, dan Pengguna Teknis  
**Arsitektur:** Monorepo (Rust Core + Axum/Tauri + Vue 3 TypeScript)

---

## 1. Latar Belakang & Masalah

Banyak alur kerja berbasis dokumen pribadi—seperti catatan riset, dokumentasi teknis internal, dan basis pengetahuan (*knowledge base*)—membutuhkan pencarian semantik dan tanya jawab berbasis AI. Namun, solusi RAG berbasis *cloud* sering menimbulkan kendala:
1. **Privasi Data:** Dokumen sensitif harus diunggah ke server eksternal.
2. **Latensi & Ketergantungan Jaringan:** Proses *indexing* dan pencarian bergantung pada API pihak ketiga.
3. **Minim Observability:** Pengguna sulit mengevaluasi apakah jawaban AI yang kurang tepat disebabkan oleh *chunking* yang buruk, skor *retrieval* yang rendah, atau *prompt* LLM.

**Solusi:** Membangun mesin RAG *local-first* berkinerja tinggi menggunakan **Rust** untuk pemrosesan dokumen, *embedding*, dan pencarian vektor lokal, serta **Vue 3** untuk antarmuka interaktif dengan fitur inspeksi *chunk* dan sitasi transparan.

---

## 2. Tujuan Produk & Metrik Keberhasilan

### Tujuan Utama
* Menyediakan pengalaman tanya jawab dokumen lokal dengan privasi penuh dan latensi rendah.
* Menampilkan transparansi penuh pada tahap *retrieval* melalui skor kemiripan dan pratinjau *chunk* sumber.
* Membangun arsitektur modular (`rag-core`) yang bersih dan mudah diuji sebagai portofolio *Software/AI Engineering*.

### Metrik Keberhasilan (MVP)
* **Kecepatan Retrieval:** Pencarian vektor *Top-5* pada koleksi 1.000 *chunks* selesai dalam waktu $< 50\text{ ms}$.
* **Time-to-First-Token (TTFT):** Token jawaban pertama mulai muncul di UI dalam waktu $< 1.5\text{ detik}$ (bergantung pada *backend* LLM lokal).
* **Akurasi Sitasi:** $100\%$ klaim yang diambil dari dokumen memiliki tautan sitasi ke *chunk* dan nama file sumber yang valid.

---

## 3. Target Pengguna & User Stories

| ID | Peran | User Story | Kriteria Penerimaan |
| :--- | :--- | :--- | :--- |
| **US-01** | Pengguna | Sebagai pengguna, saya ingin mengunggah atau memilih folder dokumen lokal (`.md`, `.txt`, `.pdf`) agar sistem dapat mengindeks isinya. | Sistem menampilkan progres *indexing* per file dan status (`Indexed`, `Syncing`, `Error`). |
| **US-02** | Pengguna | Sebagai pengguna, saya ingin mengajukan pertanyaan dalam bahasa alami dan mendapatkan jawaban berdasarkan dokumen saya. | Jawaban muncul secara *streaming* dan hanya mengacu pada konteks dokumen yang relevan. |
| **US-03** | AI / Software Engineer | Sebagai pengguna teknis, saya ingin melihat potongan teks asli (*chunk*) dan skor *cosine similarity* di balik setiap jawaban. | Klik pada kartu sitasi membuka *Chunk Inspector* berisi teks lengkap, skor kemiripan, dan lokasi file. |
| **US-04** | Pengguna | Sebagai pengguna, saya ingin mengatur parameter *retrieval* (seperti jumlah `Top-K` dan *threshold* kemiripan) langsung dari UI. | Perubahan parameter langsung memengaruhi hasil *retrieval* pada pertanyaan berikutnya. |

---

## 4. Ruang Lingkup Fitur (Scope)

### 4.1 Masuk dalam MVP (In-Scope)
1. **Manajemen Dokumen & Ingestion:**
   * Impor file tunggal atau folder (`.md`, `.txt`, `.pdf` berbasis teks).
   * Deteksi perubahan file menggunakan *hash* (SHA-256) agar *re-indexing* hanya berjalan pada file baru/berubah.
   * *Recursive / paragraph-aware chunking* dengan konfigurasi `chunk_size` dan `chunk_overlap`.
2. **Local Embedding & Vector Search:**
   * Pembuatan *embedding* lokal di Rust menggunakan model ringan (misalnya `all-MiniLM-L6-v2` via ONNX Runtime / Candle).
   * Penyimpanan metadata & teks *chunk* di SQLite serta indeks vektor lokal untuk pencarian *Top-K Cosine Similarity*.
3. **Antarmuka Chat & Citation Inspector (Vue 3):**
   * *Streaming response* menggunakan Server-Sent Events (SSE) atau Tauri Events.
   * Daftar sitasi terstruktur di bawah setiap respons asisten.
   * *Modal / Drawer* **Chunk Inspector** untuk melihat detail *chunk* dan skor kemiripan.
   * Panel kontrol sederhana untuk mengatur `Top-K` (default: `5`) dan *similarity threshold*.

### 4.2 Di Luar MVP (Out-of-Scope / Fase Berikutnya)
* OCR untuk dokumen PDF hasil pindaian (*scanned image PDF*).
* Autentikasi multi-pengguna dan sinkronisasi *cloud*.
* *Fine-tuning* model *embedding* atau LLM di dalam aplikasi.

---

## 5. Persyaratan Teknis & Arsitektur

### 5.1 Kontrak Data Utama (`schemas/`)
* **`DocumentMeta`:** `id`, `filename`, `file_path`, `sha256`, `chunk_count`, `status`, `updated_at`.
* **`DocumentChunk`:** `id`, `document_id`, `chunk_index`, `content`, `token_count`, `embedding`.
* **`RetrievedCitation`:** `chunk_id`, `document_id`, `filename`, `content`, `similarity_score`.
* **`QueryRequest`:** `query`, `top_k`, `min_score`, `collection_id`.

### 5.2 Persyaratan Non-Fungsional
* **Concurrency & Responsivitas:** Proses *embedding* dokumen berjalan di *background worker* (`tokio::spawn`) agar tidak memblokir *endpoint* chat atau antarmuka UI.
* **Resiliensi:** Kegagalan mem-parsing satu file rusak tidak boleh menghentikan proses *indexing* file lainnya dalam satu *batch*.
* **Portabilitas:** Logika inti terisolasi di *crate* `rag-core` tanpa ketergantungan pada framework web atau UI tertentu.

---

## 6. Risiko & Mitigasi

| Risiko | Dampak | Strategi Mitigasi |
| :--- | :--- | :--- |
| Ukuran *chunk* terlalu besar atau memotong kalimat penting. | Konteks tidak relevan sehingga kualitas jawaban menurun. | Gunakan pemecahan berbasis batas paragraf/kalimat dengan *overlap* 10–15% dan sediakan *Chunk Inspector* untuk evaluasi cepat. |
| Proses *embedding* ratusan file memakan waktu lama di CPU. | UI terasa lambat atau *timeout*. | Lakukan *batching* pada inferensi *embedding*, gunakan proses asinkron di latar belakang, dan tampilkan *progress bar* di Vue. |
| Halusinasi LLM saat konteks tidak ditemukan di dokumen. | Jawaban menyesatkan pengguna. | Terapkan *minimum similarity threshold*; jika tidak ada *chunk* yang lolos ambang batas, kembalikan pesan bahwa informasi tidak ditemukan di dokumen. |
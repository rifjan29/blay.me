# ADR-0002 — SQLite via `rusqlite` Bundled, Single-Writer Actor, SQL Migrations

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS DATA-01..12, PERF-03, REL-01..06

## Context

Aplikasi butuh penyimpanan lokal yang andal untuk setting, tema, snapshot agregat, statistik harian, sesi aktivitas, sesi break/focus, dan riwayat notifikasi. Tidak ada server; data harus tetap di perangkat pengguna. Kebutuhan: migrasi berversi, transaksi, prepared statements, retensi, backup/recovery, dan penulisan yang tidak membebani disk/baterai. Pilihan umum: `rusqlite` (sinkron, bundled) atau `sqlx` (async, compile-time checks, perlu runtime/query files); ORM penuh menambah kompleksitas.

## Decision

1. **SQLite di-embed** melalui crate `rusqlite` dengan fitur `bundled` (tidak bergantung library SQLite sistem; versi konsisten di semua OS).
2. **Tanpa ORM.** Query SQL eksplisit, semua parameter di-bind (prepared statements), tidak ada interpolasi string.
3. **Migrasi SQL berversi** disimpan sebagai file `.sql` di `crates/blay-storage/migrations/` dan di-embed dengan `include_str!`. Runner kecil milik proyek membaca `schema_migrations`, menerapkan migrasi yang belum ada, masing-masing dalam satu transaksi; gagal = rollback dan error. Tidak menambah crate migrasi eksternal pada MVP.
4. **Single-writer actor:** satu OS thread memiliki `rusqlite::Connection` untuk menulis. Semua perintah tulis melalui channel berkapasitas terbatas. Query baca memakai koneksi read-only terpisah pada `spawn_blocking` dengan semaphore (maks. 2 query bersamaan).
5. **Pragma standar:** `journal_mode=WAL`, `synchronous=NORMAL`, `foreign_keys=ON`, `busy_timeout=5000`, `temp_store=MEMORY`. `wal_checkpoint(TRUNCATE)` saat shutdown.
6. **Skema awal** mengikuti ER diagram di `02-architecture.md`: `schema_migrations`, `settings`, `themes`, `system_snapshots`, `hourly_statistics`, `daily_statistics`, `activity_sessions`, `break_sessions`, `focus_sessions`, `notification_history`.
7. **Penulisan teragregasi:** snapshot ditulis maksimal 1 baris/menit; event pengguna ditulis segera. Tidak ada penulisan per tick sensor (ADR-0005).
8. **Retensi** dijalankan job berkala per batch kecil; penghapusan data pengguna disediakan sebagai command eksplisit.
9. **Backup** memakai fitur backup SQLite/`VACUUM INTO` ke file sementara di dalam direktori app data lalu rename atomik; restore memvalidasi `quick_check` sebelum mengganti DB. Lokasi backup tidak dapat ditentukan bebas oleh frontend.
10. **Integritas:** `PRAGMA quick_check` saat startup; DB korup dikarantina dengan nama bertimestamp, DB baru dibuat, pengguna diberi tahu (tidak menghapus diam-diam).
11. **Lokasi:** `app_data_dir` dari Tauri (identifier `me.blay.desktop`), file `blay.db`; direktori `backups/` dan `logs/` terpisah.

## Consequences

**Positif**
- Satu file DB, mudah di-backup, tidak butuh service eksternal.
- `bundled` menghilangkan perbedaan versi SQLite antar OS.
- Satu writer menghilangkan `SQLITE_BUSY` antar task dan membuat urutan transaksi deterministik.
- SQL eksplisit mudah diaudit untuk privasi (tidak ada hidden query dari ORM).

**Negatif / risiko**
- Penulisan blocking harus diisolasi di thread khusus; handler IPC tidak boleh menyentuh `Connection` langsung.
- SQL ditulis manual → butuh test migrasi dan test query yang disiplin.
- Koneksi read-only tambahan harus dibuka dengan benar dan ditutup saat shutdown.
- Kehilangan data maksimal ~60 detik aktivitas terakhir jika crash (segmen belum ditutup); diterima sebagai trade-off write budget.

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| `sqlx` | Async runtime overhead & kompleksitas compile-time query; SQLite lokal lebih sederhana dengan single writer. |
| Diesel/SeaORM | ORM menambah dependency & abstraksi; query sederhana dan skema kecil tidak membutuhkannya. |
| `tauri-plugin-sql` | Mengekspos SQL ke frontend → melanggar prinsip tidak ada akses langsung data/OS dari frontend. |
| JSON file | Tidak transaksional, sulit query/agregasi, risiko korupsi lebih tinggi. |
| Menulis setiap tick ke DB | Membebani disk/baterai, DB cepat membengkak. |

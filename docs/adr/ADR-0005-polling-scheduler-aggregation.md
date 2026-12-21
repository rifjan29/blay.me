# ADR-0005 — Adaptive Polling Scheduler, Ring Buffer, Tiered Aggregation

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS MON-11..15, PERF-01..06, DATA-06/09; ADR-0002

## Context

Monitoring yang naif (polling semua sensor tiap detik + tulis DB tiap tick) akan membuang CPU, baterai, dan kapasitas disk. Tiap sensor punya karakteristik berbeda: CPU/RAM berubah cepat, baterai/storage lambat, suhu sedang, jaringan butuh delta counter, proses hanya relevan saat dashboard dibuka. Frontend juga bisa punya beberapa window (widget + dashboard) yang tidak boleh memicu polling ganda.

## Decision

1. **Satu scheduler di Rust** (`blay-monitoring`) memiliki semua polling. Frontend tidak pernah memicu polling; frontend hanya mengonsumsi event.
2. **Grup independen** dengan interval & refresh selektif:
   - `cpu_ram` 2 dtk · `network` 3 dtk · `thermal` 5 dtk · `gpu` 5 dtk · `battery` 30 dtk · `storage` 60 dtk · `system` 60 dtk · `processes` 5 dtk hanya saat dashboard terlihat.
   - Minimum yang diizinkan: cpu_ram/network 1 dtk, thermal/gpu 2 dtk, battery 10 dtk, storage 30 dtk, processes 2 dtk.
   - Interval pengguna disimpan di settings; di luar rentang ditolak validasi.
3. **Mode latar (background cadence)** otomatis saat tidak ada window terlihat (widget hidden/tray-only + dashboard tertutup):
   - `cpu_ram` 30 dtk, `battery` 60 dtk, `storage` 300 dtk, `system` 300 dtk; `network`, `thermal`, `gpu`, `processes` dilewati.
   - Transisi foreground ↔ background seketika memicu satu refresh penuh grup yang relevan.
   - Wellbeing idle polling tetap berjalan karena fitur inti (screen time/pengingat) harus akurat, tetapi hanya memanggil API idle OS murah (5 dtk) — bukan pembacaan sensor penuh.
4. **Implementasi:** supervisor task memegang `CancellationToken` dan `JoinSet`; tiap grup task memiliki guard `in_flight`. Perubahan konfigurasi: cancel → tunggu task lama selesai (timeout) → mulai task baru. Pembacaan blocking di `spawn_blocking`.
5. **Ring buffer in-memory** berukuran tetap (default 180 sampel per seri untuk CPU/RAM/network; 60 untuk termal) untuk grafik real-time. Tidak ada alokasi tak terbatas; data lama ditimpa.
6. **Agregasi bertingkat:**
   - Tiap menit: `system_snapshots` (1 baris: rata-rata metrik, puncak di `extra_json`, status unavailable disimpan sebagai NULL + alasan di `extra_json`), update `daily_statistics`.
   - Tiap jam: rollup `hourly_statistics`; bersihkan snapshot melewati retensi (default 7 hari).
   - Tiap 6 jam: pruning tabel lain sesuai retensi; incremental vacuum terkendali.
   - Retensi dapat diubah pengguna dalam batas aman 1–3650 hari per kategori (default: snapshot 7h, hourly 90h, daily 365h, activity/break/focus 365h, notifikasi 90h).
7. **Write budget:** target ≤ 2 transaksi/menit steady-state. Event pengguna (ganti setting, selesai break) ditulis segera. Agregat non-kritis di-drop bila channel writer penuh dan direkonstruksi dari bucket berikutnya; monitoring tidak pernah terblokir oleh DB.
8. **Publisher event** memakai `watch` channel (latest value) sehingga window yang lambat tidak menumpuk antrean; pengiriman hanya ke window yang terlihat, di-throttle ~2 dtk.
9. **Tidak ada catch-up tick** setelah suspend: tick yang terlewat dilewati begitu saja (mencegah burst pembacaan saat resume).

## Consequences

**Positif**
- Beban idle rendah; nilai berubah cepat tetap segar saat UI terlihat; sensor lambat tidak dibaca berlebihan.
- Tidak ada duplikasi polling; DB kecil dan prediktabel (≈ 1.440 baris snapshot + 24 rollup per hari).
- Test dapat memakai waktu dipercepat (`tokio::time::pause`) dan fake provider untuk memverifikasi jumlah panggilan.

**Negatif / risiko**
- Data historis granularitas 1 menit, bukan per detik; grafik historis adalah agregat. Grafik real-time tetap per 2–3 dtk dari ring buffer.
- Crash dapat kehilangan ≤ 60 dtk aktivitas/agregat terakhir.
- Saat window latar dibuka kembali, ada satu refresh penuh yang bisa terasa sedikit lebih lambat (acceptable, diukur).
- Banyak timer kecil harus diuji agar tidak bocor saat rekonfigurasi berulang.

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| Polling di frontend per window | Duplikasi antar window; berhenti saat window hidden; tidak bisa mengisi DB; tidak dapat dipercaya untuk wellbeing. |
| Satu interval global untuk semua sensor | Boros untuk sensor lambat atau terlalu lambat untuk CPU. |
| Tulis setiap sampel ke DB | Melebihi write budget, DB membengkak, boros baterai. |
| Tanpa mode latar | Boros baterai saat widget disembunyikan. |
| Push event dari OS (inotify/perf counters) | Tidak portabel, coverage terbatas; bisa dipertimbangkan untuk optimasi masa depan. |

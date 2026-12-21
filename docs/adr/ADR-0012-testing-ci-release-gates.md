# ADR-0012 — Testing Strategy, CI Matrix, Release Gates

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS §8, PERF/REL/A11Y/PORT, aturan proyek §13/§16; `08-mvp-acceptance-criteria.md`

## Context

Aplikasi menyentuh OS API yang berbeda antar platform, punya state machine waktu yang rawan bug, dan target resource yang harus dibuktikan dengan pengukuran. Mock data tidak boleh dipakai sebagai data produksi. Pengujian manual saja tidak cukup, tetapi E2E otomatis lintas OS untuk aplikasi Tauri juga terbatas: `tauri-driver`/WebDriver mendukung Linux (WebKitWebDriver) dan Windows (msedgedriver), **tidak** mendukung macOS; sensor nyata juga tidak dapat disimulasikan sepenuhnya di CI.

## Decision

1. **Piramida pengujian:**
   - **Rust unit tests** (mayoritas): state machine wellbeing (semua transisi, idle edge, gap/suspend, DST/day boundary), scoring & rules (boundary values), ring buffer, cadence scheduler (tokio paused time), validasi input, token/theme lookup, retention cutoffs.
   - **Integration tests (Rust)**: SQLite migrations (fresh, incremental, rollback on failure, idempotent), repository round-trips, retention pruning, backup/restore, DB corruption handling, aggregator 1-minute/hourly writes, command handler functions dengan `AppState` (tanpa Tauri runtime bila mungkin), provider contract tests (dengan fake provider untuk engine; dengan OS nyata untuk provider).
   - **Provider contract tests** dijalankan di CI per OS: setiap method tidak panic, selesai dalam timeout, nilai dalam rentang benar, unavailable ≠ 0, tidak ada panggilan privileged. Test yang gagal karena hardware CI tidak punya sensor harus memverifikasi status `Unavailable` bukan memaksa nilai.
   - **Frontend tests**: Vitest + React Testing Library — token completeness (semua 9 kombinasi), scan larangan hardcoded color, ThemeProvider live switch, widget render (termasuk N/A), interaksi klik vs drag, break toast/relax controls (audio tidak start tanpa klik), settings persistence calls, accessibility roles/labels, reduced-motion.
   - **E2E smoke (opsional untuk MVP, target Phase 6):** `tauri-driver` di Linux (Xvfb) dan Windows: launch, tray/command smoke, buka dashboard, ganti tema, setting tersimpan. macOS tidak tercakup E2E otomatis → checklist manual.
   - **Manual test matrix** (`tests/manual/`): multi-monitor/DPI, X11 vs Wayland (GNOME/KDE), tanpa compositor, sleep/resume, lock/unlock, notifikasi + DND, izin notifikasi macOS/Windows, install/uninstall, autostart, 72h soak.
2. **Determinisme waktu:** semua kode waktu memakai port `Clock`/`tokio::time`; test memakai fake clock/paused time. Test tidak boleh `sleep` lama (kecuali integration soak bertanda khusus).
3. **Data uji:** fixture snapshot/telemetry disimpan di `tests/` dan diberi label jelas sebagai **TEST FIXTURE**. Tidak ada fallback ke fixture di build produksi. Simulator referensi (Sensor N/A, Auto-Hide Sim, Docker statis) dihapus dari produksi.
4. **CI matrix (GitHub Actions):** `ubuntu-22.04` (atau 24.04), `windows-latest`, `macos-latest` (arm64) — minimal `cargo test --workspace`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `cargo audit`/`cargo deny`, frontend `tsc --noEmit`, `eslint`, `vitest run`, `npm audit`, build Tauri (`tauri build --debug` atau `cargo check`). Linux menjalankan test X11 di Xvfb; Wayland diuji manual/VM.
5. **Benchmark & soak (Phase 6, dijadwalkan):**
   - Metodologi: hardware referensi low-end (mis. 4 core/8 GB, dan bila memungkinkan laptop 2018), ukur total RSS semua proses aplikasi + turunannya, CPU% rata-rata 10 menit idle, jumlah transaksi DB (`sqlite3` trace/counter), startup time (sampai tray siap & dashboard paint), ukuran DB setelah 24 jam/7 hari.
   - Skenario: (a) tray-only idle 10 menit; (b) widget-only idle 10 menit; (c) dashboard terbuka 10 menit; (d) soak 72 jam dengan ganti tema & sleep/resume; (e) audio Relax 30 menit.
   - Hasil dicatat sebagai laporan (`docs/reports/`) — angka aktual, bukan klaim. Target di SRS PERF adalah gate; kegagalan memicu optimasi atau waiver tertulis.
6. **Release gates (Phase 6):** semua test & audit hijau; checklist manual per OS ditandatangani dengan catatan keterbatasan; benchmark memenuhi target atau ada waiver; tidak ada temuan high/critical; build & packaging (Linux `.deb`/AppImage dan/atau `.rpm`, Windows `.msi`/NSIS, macOS `.dmg`/`.app`); signing/notarization bila kredensial tersedia (jika tidak, artifact ditandai unsigned dev build); `THIRD_PARTY_NOTICES` dan dokumen privasi tersedia.
7. **Definition of Done** (setiap task): diimplementasikan, ada test relevan atau langkah manual terdokumentasi + hasil, tidak ada regresi, clippy/tsc/eslint bersih, dokumentasi diperbarui bila perilaku/kontrak berubah, tidak ada data mock di jalur produksi.

## Consequences

**Positif**
- Bug waktu/state machine dan regresi lintas OS tertangkap lebih awal.
- Target performa dibuktikan dengan angka; tidak ada klaim tanpa bukti.
- Batas jelas antara test fixture dan data produksi.

**Negatif / risiko**
- CI matrix 3 OS menambah waktu & (untuk macOS) biaya runner.
- Sensor nyata di CI runner sering tidak tersedia → kontrak hanya bisa memverifikasi unavailable; verifikasi nilai nyata tetap butuh manual test di hardware.
- E2E terbatas di macOS; mengandalkan checklist manual yang disiplin.
- Benchmark di VM tidak mewakili hardware nyata; butuh perangkat referensi.

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| Hanya unit test | Tidak menangkap masalah migrasi, integrasi DB, interaksi IPC. |
| Mock semua provider di semua test | Melanggar aturan "mock tidak boleh jadi data produksi"; bug adapter OS tidak terdeteksi. |
| E2E semua fitur dengan WebDriver | Lambat, rapuh, tidak didukung di macOS. |
| Mengklaim performa tanpa benchmark | Melanggar aturan proyek. |

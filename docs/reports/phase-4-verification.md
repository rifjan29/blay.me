# Phase 4 Verification Report

- **Tanggal:** 2026-12-20
- **Scope:** Phase 4 — Recommendation Engine & Device Health: crate murni `blay-recommendations` (6 rules, threshold, sub-score, weighted score + renormalisasi, coverage threshold, disclaimer, rate limit Critical), persistensi `health_score`/`health_coverage_pct`, notifikasi Critical dengan cooldown 15 menit, UI Health summary + insight cards di Overview/Wellbeing, Data controls (hapus riwayat bertahap, backup manual, daftar backup, restore tervalidasi), dan perluasan retensi notifications/activity.
- **Lingkungan lokal:** Linux (container `whoami`), Node.js v22.14.0, npm 10.9.2, Rust 1.100.1, Tauri CLI 2.13.1. Sesi desktop: `XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-0`, `DISPLAY=:0` (XWayland; **bukan** sesi X11 native).
- **Catatan kejujuran:** Verifikasi dijalankan di **Linux** lewat unit/integration/component test dan build lokal. Tidak ada commit git/push remote (workspace bukan repo git). Windows/macOS dan CI matrix 3 OS belum dieksekusi. Verifikasi manual runtime desktop (smoke `tauri dev`, notifikasi native nyata, hapus/backup/restore melalui IPC Tauri nyata) belum dijalankan; gap dirinci di bagian akhir.

## Hasil Perintah

| Pemeriksaan | Perintah | Hasil |
|---|---|---|
| TypeScript | `npm run typecheck` (bagian dari `npm run check`) | lulus |
| ESLint | `npm run lint` | lulus tanpa warning/error |
| Scan warna hardcoded | `npm run check:colors` | lulus — token terpusat di `src/theme/tokens.css`; komponen Phase 4 hanya memakai variabel/class token |
| Test frontend | `npm run test` | lulus — 9 file test, 89 test |
| Build frontend | `npm run build` | lulus — `dist/assets/index-CyZfbEL_.js` ~386.62 kB (gzip 108.84 kB), CSS ~49.94 kB (gzip 9.10 kB) |
| Format Rust | `cargo fmt --all -- --check` | lulus |
| Clippy | `cargo clippy --workspace --all-targets --offline -- -D warnings` | lulus tanpa warning |
| Test Rust | `cargo test --workspace --offline` | lulus — 174 test |
| Audit npm produksi | `npm audit --omit=dev` | tidak dijalankan ulang; tidak ada dependensi baru ditambahkan di Phase 4 |
| Audit dependensi Rust | `cargo audit` / `cargo deny` | belum dijalankan — tool tidak terpasang |
| Smoke desktop interaktif | `npm run tauri dev` | tidak dijalankan untuk Phase 4; verifikasi UI lewat component test jsdom dan build frontend |

### Rincian Test Rust (174)

| Crate | Jumlah | Cakupan utama Phase 4 |
|---|---:|---|
| `blay-recommendations` | 20 | `tests/engine.rs`: default/weights ADR-0011 (20/20/20/15/15/10), boundary inklusif/eksklusif tiap band CPU, RAM+swap, thermal/storage/battery/wellbeing, renormalisasi bobot saat dimensi unavailable, coverage < 60% / dimensi wajib hilang → `Insufficient` tanpa skor, semua unavailable → `Unavailable` (bukan skor rendah), status overall, flag dimensi critical meski skor tinggi, 6 rules (CPU sustained, RAM + proses dominan, thermal tanpa saran fan/governor, storage manual-only, battery informational, wellbeing break/Relax), tidak ada rekomendasi untuk dimensi unavailable, determinisme + serialisasi camelCase, threshold configurable + fallback default invalid, cooldown Critical 15 menit per rule |
| `blay-storage` | 46 | 7 unit + 11 migrasi + 12 Phase 2 + 9 `phase4_storage.rs` + 7 repositories. Phase 4: deletion counts metrics/notifications/all + preservasi wellbeing/settings/tema, query cooldown `notification_history` Critical/shown, backup round-trip via online API, penolakan backup korup/tidak lengkap tanpa mengubah data live, listing/pruning 7 terbaru, retensi notifications (90 hari) dan activity sessions (365 hari) |
| `blay-desktop` (`src-tauri`) | 27 | 6 unit test `health.rs`: semua sensor unavailable → Unavailable tanpa skor palsu, bacaan nyata → breakdown + top process, alasan unavailable dipertahankan (tidak jadi 0), rata-rata CPU hanya 150 sampel terbaru series, thermal memilih terpanas dari thermal/GPU + mapping charging, mapping rule→notification kind tertutup; 1 unit test `commands/data.rs`: validasi nama file `blay-backup-<digit>.db`; 20 test Phase 2–3 tetap lulus |
| `blay-core` | 37 | tidak berubah (termasuk batas `RetentionConfig` 90/365) |
| `blay-monitoring` | 16 | tidak berubah |
| `blay-platform` | 9 | tidak berubah |
| `blay-wellbeing` | 19 | tidak berubah |
| **Total** | **174** | |

### Rincian Test Frontend (89)

| File | Jumlah | Cakupan utama Phase 4 |
|---|---:|---|
| `src/windows/DashboardApp.test.tsx` | 28 | 10 test baru Phase 4: skor + breakdown 6 dimensi (nilai, unit °C/%, status, bobot efektif, kontribusi, alasan) + coverage + disclaimer; kartu rekomendasi sebagai teks ter-escape (`<img>` dari nama proses tidak dieksekusi) tanpa tombol aksi + catatan informational; `Insufficient` (skor/ring disembunyikan, coverage 45%, alasan permission denied/no hardware) dan `Unavailable` (semua N/A); state loading + retry error; `health:update` lebih baru diterapkan dan yang lebih lama diabaikan; insight khusus wellbeing di tab Wellbeing (tanpa storage); input retensi Notification history 90 dan Activity sessions 365; konfirmasi inline sebelum delete metrics/notifications/all + pesan jumlah baris; create/list/restore backup dengan konfirmasi + reload settings (`notificationsEnabled=false`); error backup list + tombol retry + error delete |
| `src/App.test.tsx` | 6 | mock Phase 4 ditambahkan; alur bootstrap/window/error/tema tetap lulus |
| `src/windows/WidgetApp.test.tsx` | 11 | tidak berubah |
| `src/windows/RelaxApp.test.tsx` | 5 | tidak berubah |
| `src/features/wellbeing/ToastHost.test.tsx` | 2 | tidak berubah |
| `src/theme/ThemeProvider.test.tsx` | 5 | tidak berubah |
| `src/theme/theme.test.ts` | 4 | tidak berubah |
| `src/lib/ipc/errors.test.ts` | 3 | tidak berubah |
| `src/test/securityConfig.test.ts` | 4 | tidak berubah |
| **Total** | **89** | |

### File Implementasi Utama Phase 4

- **Engine murni:** `crates/blay-recommendations/src/{lib,input,output,rules,scoring,thresholds}.rs` — tanpa IO/clock; `None` tidak pernah menjadi 0.
- **Storage:** `crates/blay-storage/src/repo/{data_control,backup,metrics}.rs` — deletion bertransaksi + hitungan, backup `VACUUM INTO` + rename atomik, validasi `quick_check` + tabel wajib, restore via online backup API lalu migrasi maju; retensi notifications/activity.
- **Runtime Tauri:** `src-tauri/src/health.rs` — input dari snapshot/series terbaru + break schedule, task tick 5 dtk, persist maksimal sekali/60 dtk lewat single writer, emit `health:update` hanya ke `main` terlihat, notifikasi Critical di-gate settings/izin/break notifications + cooldown per rule; `src-tauri/src/commands/{health,data}.rs` dan registrasi di `src-tauri/src/lib.rs`.
- **IPC/DTO:** `src-tauri/src/ipc/dto.rs` (`HealthEvaluationDto`, `HistoryDeletionDto`, `BackupInfoDto`, `RestoreBackupInput/Dto`, field retensi baru), `src/lib/ipc/{types,commands,events}.ts`.
- **UI:** `src/hooks/useHealth.ts`, `src/lib/health.ts`, `src/features/health/HealthSummary.tsx`, `src/features/health/InsightCards.tsx`, `src/features/dashboard/DataControls.tsx`; integrasi di `OverviewPanel`, `WellbeingPanel`, `SettingsPanel`, `DashboardApp`, `useSettings.adoptSettings`.
- **Fixture:** `src/test/fixtures.ts` (`SAMPLE_HEALTH`, `ALERT_HEALTH`, `INSUFFICIENT_HEALTH`, `UNAVAILABLE_HEALTH`, retensi 90/365).

## Pemetaan Acceptance Criteria (AC-REC-01..06, AC-DATA-05/06)

| Kriteria | Status | Bukti / catatan |
|---|---|---|
| AC-REC-01: 6 rule MVP + boundary + deterministik | **Terpenuhi (unit/integration)** | 20 test `blay-recommendations/tests/engine.rs` mencakup boundary tiap rule dan `deterministic_and_serializable`; engine tidak memakai IO/clock |
| AC-REC-02: bobot ADR-0011, renormalisasi, coverage | **Terpenuhi (unit)** | `defaults_match_adr_and_weights_sum_to_100`, `weights_renormalize_when_dimension_unavailable`, `insufficient_coverage_or_missing_required_dimension_hides_score` |
| AC-REC-03: coverage < 60% / dimensi wajib hilang → Insufficient; semua unavailable → Unavailable | **Terpenuhi (unit + storage wiring + frontend)** | Engine tests, `health.rs::all_unavailable_sensors_report_unavailable_not_a_fake_low_score`, `DashboardApp.test.tsx` memverifikasi skor/ring tidak dirender untuk kedua status |
| AC-REC-04: UI skor + breakdown (nilai, status, bobot efektif, kontribusi, alasan) + disclaimer | **Terpenuhi lewat otomatized test; visual manual belum** | `HealthSummaryCard` merender semua field + label `Indicative — not a hardware diagnostic`; 6 item breakdown diuji di `DashboardApp.test.tsx`; belum ada pemeriksaan visual di desktop nyata |
| AC-REC-05: tidak ada aksi otomatis terhadap proses/sistem; output hanya data/teks | **Terpenuhi (audit kode + test)** | `blay-recommendations` murni tanpa IO/command; kartu insight tidak memiliki tombol aksi dan diuji `queryAllByRole("button")` kosong; saran thermal tanpa fan/governor, storage manual-only, battery informational; tidak ada endpoint auto-kill/auto-delete/auto-change |
| AC-REC-06: peringatan Critical sama maksimal 1× per 15 menit | **Terpenuhi di engine/storage; runtime notifikasi belum diuji end-to-end** | `critical_notification_rate_limit_is_15_minutes_per_rule`, query `last_critical_notification_ts` + test cooldown storage; `health.rs` memakai query tersebut per notification kind, dan mencatat `notification_history` (severity Critical, action Shown) setelah `show()` native berhasil (pengiriman native interaktif belum diuji) |
| AC-DATA-05: hapus riwayat bekerja, terverifikasi DB, ada konfirmasi | **Terpenuhi (storage + frontend component)** | `phase4_storage.rs` memverifikasi hitungan & isi tabel setelah delete metrics/notifications/all serta preservasi settings/tema/wellbeing; UI mewajibkan klik konfirmasi inline dan menguji command tidak dipanggil sebelum konfirmasi; command IPC Tauri nyata belum diuji end-to-end |
| AC-DATA-06: backup manual valid & bisa restore; restore memvalidasi `quick_check` | **Terpenuhi (storage + unit nama file) sebagian** | `phase4_storage.rs` round-trip backup/restore, penolakan backup korup/tidak lengkap tanpa menyentuh data live, prune 7; `validate_backup` menjalankan `quick_check`; `validate_backup_file_name` unit test; jalur command + reload tray/window/theme nyata belum diuji end-to-end |

## Gap yang Terbuka / Belum Terverifikasi

1. **Smoke manual runtime desktop:** `tauri dev` belum dijalankan untuk Phase 4; tampilan ring/breakdown/insight card di WebView nyata, emit `health:update` real-time, dan reload UI setelah restore belum diverifikasi visual/interaktif.
2. **Notifikasi Critical native:** pengiriman notifikasi native + gate izin + cooldown runtime nyata belum diuji manual; halaman/aksi `notification_history` untuk Critical baru diuji di query storage. ~~Rule `cpu_sustained_high` dan `ram_dominant_process` (dan rule lain di luar pemetaan khusus) memakai kind `System` agar enum `NotificationKind` tetap tertutup; pemetaan ini diuji sebagai kontrak tertutup, tetapi pengalaman UX notifikasinya belum dievaluasi manual. Karena cooldown query berjalan per kind, dua rule berbeda yang sama-sama memetakan ke `System` berbagi jendela cooldown 15 menit (lebih ketat dari per-rule); perilaku ini perlu diputuskan sebelum release.~~ **Diselesaikan saat stabilisasi:** `CriticalCooldownTracker` melacak cooldown per rule di memori (fallback DB per kind hanya saat cold start untuk rule yang belum terbit); CPU dan RAM tidak lagi saling menekan. Test `critical_cooldown_tracks_cpu_and_ram_rules_independently` lulus; pengiriman native interaktif tetap pending.
3. **Command IPC end-to-end:** command `get_health_evaluation`, `delete_*`, `create_backup`, `list_backups`, `restore_backup` terdaftar dan lolos kompilasi/clippy, tetapi tidak ada integration test Tauri runtime yang memanggil command dengan window nyata; delete/backup/restore diuji di lapisan storage dan UI dengan mock IPC. Efek samping restore pada `monitor.update_polling`, tray, dan `window_manager.apply_settings` belum diuji otomatis/end-to-end. **Addendum (2026-12-20, stabilisasi):** `delete_metrics_history` kini juga memanggil `runtime.publish_update()`, `delete_notification_history` memanggil `publish_health_now()`, dan task `health.rs` memakai cooldown per rule; verifikasi runtime end-to-end tetap pending.
4. **Task health runtime:** tick 5 dtk, persist ≤60 dtk (hanya bila ada snapshot; `persist_health_evaluation` mengembalikan `false` bila belum ada snapshot), dan emit hanya saat `main` terlihat belum diinstrumentasi pada runtime nyata; logika input/evaluasi diuji lewat fungsi murni/unit test.
5. **Retensi:** pruning notifications dan activity sessions diuji di storage; task retensi 6 jam di runtime tidak diobservasi manual. Default 90 hari notifications dan 365 hari activity dipertahankan dan diekspos di Settings.
6. **Lintas OS:** semua verifikasi hanya Linux; perilaku provider/notifikasi/tray/backup path di Windows/macOS dan CI matrix 3 OS belum dijalankan.
7. **Divergensi kontrak event:** implementasi memakai `health:update` (main terlihat); event `recommendations:update`/`capabilities:update` yang sempat direncanakan di arsitektur lama tidak dibuat. Dokumentasi arsitektur/roadmap telah disesuaikan dan mencatat divergensi ini.
8. **Audit & benchmark:** `cargo audit`/`cargo deny` tidak tersedia; `npm audit` tidak dijalankan ulang karena tidak ada dependensi baru; benchmark ukuran DB/CPU task health belum dijalankan.

## Rekomendasi

Phase 4 dapat diterima sebagai **implementasi lokal Linux yang teruji lewat unit/integration/component test, dengan gap verifikasi runtime manual dan lintas OS yang terdokumentasi**. Sebelum release gate Phase 6, disarankan: (1) jalankan smoke manual `tauri dev` untuk health card, notifikasi Critical, hapus riwayat, dan backup/restore nyata; (2) tambahkan integration test command Tauri atau harness runtime untuk delete/backup/restore; (3) jalankan CI matrix 3 OS, `cargo audit`/`cargo deny`, dan `npm audit`; (4) putuskan apakah notifikasi Critical untuk rule CPU/RAM perlu kind khusus atau tetap `System`. Persetujuan pengguna diperlukan sebelum memulai Phase 5 (post-MVP).

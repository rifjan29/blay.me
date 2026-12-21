# 05 — Development Roadmap

- **Status:** Phase 1–4 terimplementasi serta diverifikasi otomatis lokal di Linux (2026-12-20); Phase 6 baru sebagian (kesiapan Linux: recovery/lifecycle/transparency/security scan/notices/checklist/benchmark script/audit npm). CI matrix 3 OS sudah ditulis tetapi belum dieksekusi; gap verifikasi lintas OS, manual X11/Windows/macOS, benchmark/soak, `cargo audit`/`cargo deny`, dan packaging terdokumentasi di `reports/phase-6-linux-readiness.md`. Phase 5 (post-MVP) belum dimulai dan menunggu persetujuan.
- **Tanggal:** 2026-12-20
- **Prinsip:** setiap phase punya tujuan, deliverable, dan exit criteria; phase berikutnya tidak dimulai sebelum exit criteria terpenuhi dan disetujui. Estimasi durasi bersifat indikatif, bukan komitmen.
- **MVP (v0.1.0):** Phase 1–4 + release gate Phase 6. **Phase 5 = post-MVP (v0.2).**

---

## Ringkasan Milestone

| Phase | Fokus | Estimasi indikatif | Milestone |
|---|---|---|---|
| 0 | Perencanaan & persetujuan (dokumen ini) | — | Plan approved |
| 1 | Fondasi: workspace, DB + migrasi, design tokens, skeleton Tauri/React, CI | 3–5 hari | Skeleton builds & tests green |
| 2 | Desktop Core, tray, window/widget, tema, monitoring inti, persistensi | 1,5–2,5 minggu | App usable: widget + dashboard real data |
| 3 | Wellbeing (screen time, idle/lock, break, focus) + Relax Mode | 1–1,5 minggu | Daily rhythm features working |
| 4 | Recommendation engine, health score, insights, data controls | 4–6 hari | MVP feature-complete |
| 5 | Developer Companion, Docker monitoring, network diagnostics | 1–2 minggu | **POST-MVP v0.2** |
| 6 | Cross-platform testing, performance, security audit, packaging & release | 1,5–2,5 minggu | v0.1.0 release |

> Catatan: sebagian aktivitas Phase 6 (CI matrix, security audit, benchmark) dijalankan inkremental sejak Phase 1–4; Phase 6 adalah gate akhir dan packaging.

---

## Phase 0 — Perencanaan (Sekarang)

**Tujuan:** menyepakati requirement, arsitektur, risiko, dan batas MVP sebelum menulis kode.

**Deliverable:** `00`–`08` + ADR-0001…0012 + struktur repo kosong.

**Exit criteria:**
- Keputusan D-01 s.d. D-10 di `00-requirements-analysis.md` disetujui atau dikoreksi.
- Dokumen SRS, arsitektur, ADR, roadmap, risk register, MVP acceptance criteria disetujui.
- Tidak ada kode fitur yang ditulis sebelum persetujuan.

---

## Phase 1 — Fondasi

**Status (2026-12-18):** terimplementasi dan terverifikasi lokal di Linux; eksekusi CI matrix Windows/macOS dan smoke test manual kedua OS masih pending. Lihat `reports/phase-1-verification.md`.

**Status (2026-12-20):** tetap sama; pekerjaan Phase 2 tidak mengubah kontrak Phase 1 yang sudah lulus.

**Tujuan:** kerangka yang bisa di-build, diuji, dan menjadi kontrak bagi phase berikutnya.

**Deliverable:**
1. Scaffold Cargo workspace + `src-tauri` + React/Vite/TS/Tailwind/Vitest; `Cargo.toml`, `package.json`, config lint/format.
2. `blay-core`: model inti (`SensorValue<T>`, `UnavailabilityReason`, snapshot, setting keys, capability) + port traits minimal.
3. `blay-storage`: `0001_init.sql` (seluruh tabel + index), migrator, seed 9 tema, test fresh/incremental/idempotent/rollback.
4. `src/theme/tokens.css` untuk 9 kombinasi + `ThemeProvider` + test kelengkapan token, kontras, scan larangan literal warna.
5. Skeleton Tauri: window `main` dasar (belum fitur), command `bootstrap` mengembalikan versi & tema aktif, capability files, CSP, logging dasar.
6. CI matrix (Linux/Windows/macOS): fmt, clippy, cargo test, tsc, eslint, vitest, build check.
7. `README` build/test per OS + catatan prasyarat (Rust toolchain, WebKitGTK deps Linux).

**Exit criteria:**
- `cargo test --workspace`, `cargo clippy -- -D warnings`, `npm run test`, `npm run lint`, `tsc --noEmit` hijau di 3 OS CI.
- Migrasi SQLite berjalan di DB baru dan DB existing; seed tema ada; rollback terbukti saat migrasi gagal.
- Semua 9 kombinasi tema mendefinisikan token lengkap; tidak ada literal warna di luar `src/theme/`.
- Aplikasi Tauri bisa dijalankan (`tauri dev`) menampilkan shell kosong; CSP & capability tidak mengizinkan fs/shell/http.
- Tidak ada mock data di jalur produksi.

---

## Phase 2 — Desktop Core, Widget, Tema, Monitoring Inti

**Status (2026-12-20):** terimplementasi dan diverifikasi lokal di Linux (sesi GNOME Wayland); lihat `reports/phase-2-verification.md` untuk perintah, hasil, dan bukti. **Belum seluruh exit criteria terpenuhi:** (1) screen time di widget belum ada (Phase 3), sehingga WIDGET-01/AC-WIDGET-01 baru sebagian; (2) verifikasi manual X11, Windows, dan macOS (drag/posisi, resize tepi kanan native, always-on-top, auto-hide X11 EWMH, tray, multi-monitor, transparansi tanpa compositor) belum dijalankan; (3) provider battery/thermal/GPU/foreground khusus Windows/macOS belum diimplementasikan; (4) CI matrix 3 OS belum dieksekusi karena repo belum di-push. Phase 3 belum dimulai dan menunggu persetujuan pengguna.

**Tujuan:** aplikasi berguna sehari-hari: tray + widget + dashboard dengan data nyata dan tema yang dapat diganti.

**Deliverable:**
1. **Desktop Core:** single-instance, tray + menu, autostart opt-in (plugin resmi), native notifications (handle izin), lifecycle, display mode (floating/tray-only/auto-hide) dengan `hidden_reasons`, window state persistence + validasi monitor.
2. **Widget:** window frameless transparan, compact bar (screen time, CPU, RAM, battery, tombol relax/hide/expand), drag/resize/opacity/preset ukuran, klik vs drag, tidak merebut fokus saat refresh, fallback Wayland/X11.
3. **Dashboard:** sidebar (Overview, Wellbeing placeholder, Settings); Overview: CPU, Memory + Thermal/Fan, Network, GPU, Storage, Battery, Top Processes, Health summary placeholder.
4. **Tema:** ThemePicker dengan preview, live switch, persist DB, system mode (bila D-01), tanpa flash.
5. **Monitoring inti:** provider CPU/RAM/swap, network throughput, storage, battery, uptime, processes; thermal/GPU best-effort Linux; capability probe; scheduler dengan interval default & mode latar; ring buffer; agregator per menit + retensi.
6. **Settings:** widget controls, interval monitoring, launch at startup, notifications, tampilan capabilities, theme previews.
7. **Storage nyata:** `system_snapshots`, `hourly_statistics`, `daily_statistics` (metrik), settings, themes.

**Exit criteria (ringkas; detail di `08`):**
- Data CPU/RAM/storage/battery/network/uptime nyata dari OS di Linux; Windows/macOS lulus contract test di CI dan minimal build/launch check; sensor tidak tersedia tampil N/A beralasan.
- Tidak ada polling dari frontend; satu scheduler; perubahan interval tidak menciptakan task ganda; event tidak dikirim ke window tersembunyi.
- Widget memenuhi WIDGET-01..11 (kecuali butir auto-hide yang boleh Unsupported di Wayland); posisi/ukuran/opacity persist di X11/Windows/macOS.
- Tema berganti tanpa restart, tersimpan setelah restart, dan tidak ada flash tema salah.
- DB mencatat ≤ 2 transaksi/menit steady-state; ukuran DB 24 jam terukur dan wajar.
- Unsupported platform / compositor jatuh ke fallback yang terdokumentasi; tidak ada crash.

---

## Phase 3 — Digital Wellbeing & Relax Mode

**Status (2026-12-20):** terimplementasi dan diverifikasi lokal di Linux (sesi GNOME Wayland); lihat `reports/phase-3-verification.md` untuk perintah, hasil, dan bukti. **Belum seluruh exit criteria terpenuhi secara lintas OS:** (1) idle/lock/suspend/DND native hanya diimplementasikan untuk Linux (X11 MIT-SCREEN-SAVER dan GNOME Wayland Mutter IdleMonitor/logind D-Bus); Windows/macOS mengembalikan `Unsupported*` (`NotImplementedOnOs`) sehingga mode degraded belum diverifikasi di kedua OS; (2) chart wellbeing memakai SVG kustom (Recharts tidak menjadi dependensi) dan timeline/statistik mingguan sudah dirender dari data SQLite; (3) verifikasi manual interaktif notifikasi native, DND, suspend/resume nyata, X11 native, serta CI matrix 3 OS belum dijalankan; (4) sesi Relax/fullscreen belum diuji manual pada sesi desktop nyata (hanya unit/component test + smoke build).

**Tujuan:** fitur "rhythm": screen time akurat, idle/lock/sleep dihormati, pengingat istirahat, fokus, dan mode relaksasi.

**Deliverable:**
1. **Wellbeing engine:** state machine (Active/Idle/Locked/Asleep/Paused) dengan port clock & monitor; idle detector per OS (X11, GNOME Wayland, Win32, macOS); session monitor (logind, WTS/power, NSWorkspace); degraded mode.
2. Persistensi `activity_sessions`, `focus_sessions`, `break_sessions`; update `daily_statistics`; rekonsiliasi shutdown/crash; handling gap suspend.
3. **Wellbeing tab:** screen time harian, focus card (start/stop), break countdown, timeline per jam, statistik mingguan (Recharts), target harian (setting).
4. **Break reminder:** scheduler berbasis waktu aktif, notifikasi native + toast, Start Break → Relax, Snooze, Dismiss, riwayat notifikasi, disable notifikasi, DND best-effort.
5. **Opt-out & data:** toggle tracking OFF menghentikan sampling & penulisan aktivitas; hapus riwayat aktivitas.
6. **Relax Mode:** window fullscreen, 5 scene SVG prosedural, audio engine 4 soundscape + volume, play hanya via klik, timer timestamp-based, pause saat suspend, exit (Esc/tombol), linkage ke break session.
7. Capability & settings untuk wellbeing (ambang idle, interval break, durasi break, snooze).

**Exit criteria:**
- Screen time harian = akumulasi state Active yang terverifikasi untuk skenario: idle, lock, unlock, suspend/resume, gap waktu, tengah malam, DST/zona waktu (unit + integration test).
- Tidak ada input hook/screenshot/screen recording; audit dependensi & kode memastikan tidak ada.
- Opt-out benar-benar menghentikan sampling idle & penulisan (integration test).
- Pengingat berbasis akumulasi aktif, snooze bekerja, tidak ada notifikasi berulang setelah disable; riwayat tercatat.
- Relax: audio tidak berbunyi sebelum klik; exit membersihkan seluruh node & timer; sesi break tercatat dan statusnya benar.
- Wayland non-GNOME menampilkan degraded/Unavailable dengan jelas; aplikasi tetap berjalan.

---

## Phase 4 — Recommendation Engine & Device Health

**Status (2026-12-20):** terimplementasi dan diverifikasi lokal di Linux; lihat `reports/phase-4-verification.md` untuk perintah, hasil, dan bukti. Enam rules, skor berbobot dengan renormalisasi/coverage threshold, penyimpanan `health_score`/`health_coverage_pct`, rate limit notifikasi Critical, UI Health summary + insight cards + Data controls, dan retensi telah diuji lewat unit/integration/component test. **Gap yang terdokumentasi:** (1) verifikasi manual runtime desktop (smoke `tauri dev`, pengiriman notifikasi Critical nyata, penghapusan/backup/restore lewat command IPC nyata) belum dijalankan — command-level delete/backup/restore diuji di storage dan komponen UI dengan mock, bukan end-to-end Tauri; (2) task health 5 dtk/60 dtk persist belum diinstrumentasi pada runtime nyata; (3) pemetaan rule→notification kind memakai kind yang tersedia (`System` untuk rule di luar thermal/storage/battery/wellbeing) dan belum ada verifikasi interaktif notifikasi native; (4) CI matrix 3 OS dan audit dependensi (`cargo audit`/`cargo deny`) belum dijalankan; (5) event yang diimplementasikan adalah `health:update` (bukan `recommendations:update`/`capabilities:update` yang sempat direncanakan). Phase 5 (post-MVP) belum dimulai dan menunggu persetujuan.

**Tujuan:** insight yang jujur dan transparan dari data yang sudah ada.

**Deliverable:**
1. `blay-recommendations`: rule engine murni, threshold table, sub-score, weighted score + renormalisasi, coverage threshold, status kategori.
2. Rules MVP 6: CPU sustained tinggi, RAM tinggi + proses dominan, termal, storage, baterai, wellbeing (durasi aktif tanpa break).
3. Rate limit peringatan Critical (15 menit) + `notification_history`.
4. UI: Health summary (ring + breakdown per dimensi + coverage + disclaimer), Insight/recommendation cards di Overview & Wellbeing, loading/empty/unavailable states.
5. Simpan `health_score` & `health_coverage_pct` di snapshot/daily; test tabel kebenaran & boundary.
6. Data controls: hapus riwayat metrics/notifications, backup manual (SHOULD), restore (SHOULD), retensi settings.

**Exit criteria:**
- Unit test untuk setiap rule & boundary, unavailable/renormalisasi, coverage < 60 → "Insufficient data", determinisme (input sama → output sama).
- UI menampilkan breakdown kontribusi & tidak ada klaim diagnosis absolut; disclaimer terlihat.
- Tidak ada aksi otomatis terhadap proses/sistem.
- Hapus riwayat bekerja dan terverifikasi di DB; retensi berjalan sesuai konfigurasi.
- Machine check: tidak ada sensor tersedia → status Unavailable, bukan skor rendah palsu.

---

## Phase 5 — Developer Companion, Docker Monitoring, Network Diagnostics (POST-MVP, v0.2)

**Tujuan (setelah MVP):** memperluas untuk developer. **Tidak dikerjakan sebelum MVP dirilis/disetujui.**

**Deliverable & gate:**
- Docker: daftar container + status + CPU/RAM (opt-in eksplisit, read-only, akses socket Docker diakui setara root; ADR terpisah wajib sebelum implementasi; tidak ada exec/start/stop di MVP fitur ini).
- Network diagnostics: interface detail, throughput per interface, latency/connectivity test **atas aksi pengguna eksplisit** (bukan telemetry; dijelaskan di UI).
- Developer Companion: indikator build/port lokal? (perlu ADR keamanan & kebutuhan pengguna sebelum spesifikasi).
- Semua fitur Phase 5 tidak boleh melanggar prinsip tanpa network tersembunyi/auto-action.

---

## Phase 6 — Cross-Platform QA, Performance, Security Audit, Packaging

**Status (2026-12-20): sebagian — Linux readiness selesai, gate rilis belum.** Sudah: pemulihan DB korup/degraded in-memory, lifecycle shutdown ≤2 dtk (token + timeout), foreground/compositor probe Linux, DST/timezone test, scheduler stress test, scan statis anti-shell/anti-network, `npm audit --omit=dev` bersih + langkah CI, `THIRD_PARTY_NOTICES.md` dari lockfile, checklist manual 3 OS, skrip benchmark Linux, dan laporan `reports/phase-6-linux-readiness.md`. **Belum:** eksekusi CI matrix 3 OS, build/launch nyata Windows/macOS, checklist manual X11 native/X11 tanpa compositor/KDE/Windows/macOS, smoke runtime `tauri dev`, benchmark 10 menit/24 jam dan soak 72 jam, `cargo audit`/`cargo deny` (tool belum tersedia), uji sandbox egress 30 menit, packaging/signing/notarization, serta sign-off acceptance criteria MVP.

**Tujuan:** membuktikan dan mengirim v0.1.0 yang stabil.

**Deliverable:**
1. **Cross-platform test matrix:** CI 3 OS + manual checklist: Linux X11, GNOME Wayland, KDE (bila memungkinkan), tanpa compositor; Windows 10/11 DPI multi-monitor; macOS Intel/Apple Silicon (sesuai akses), izin notifikasi.
2. **Performance benchmark:** laporan aktual tray-only/widget-only/dashboard idle (RSS, CPU, DB writes, startup), soak 72 jam, Relax audio 30 menit; optimasi bila di bawah target.
3. **Security audit:** capability & CSP review, cargo deny/audit, npm audit, review semua command IPC + validasi, uji sandbox tanpa jaringan (tidak ada egress), review izin OS, threat model checklist.
4. **Packaging:** Linux `.deb`/AppImage (dan `.rpm` bila feasible), Windows NSIS/MSI, macOS `.dmg`/`.app`; signing/notarization sesuai kredensial (D-08); dokumentasi instalasi & uninstall (termasuk data app).
5. **Dokumentasi rilis:** README, privacy statement (data apa disimpan, apa tidak), `THIRD_PARTY_NOTICES`, known limitations per OS, changelog.
6. **Release checklist:** semua acceptance criteria MVP (`08`) terpenuhi dengan bukti.

**Exit criteria:**
- Semua test otomatis & audit hijau di 3 OS.
- Benchmark memenuhi target atau waiver tertulis disetujui.
- Tidak ada temuan keamanan high/critical terbuka; tidak ada network egress runtime.
- Artifact rilis tersedia & bisa diinstal/dijalankan di tiap OS; keterbatasan OS terdokumentasi.
- MVP acceptance criteria ditandatangani (dengan daftar pengecualian yang disetujui, bila ada).

---

## Backlog Mapping dari Referensi UI

| Elemen referensi | Keputusan roadmap |
|---|---|
| Theme 3 warna × 3 surface + preview Settings | Phase 2 (surface axis sesuai D-01) |
| Widget drag/resize/opacity/hide/expand | Phase 2 |
| Overview cards (CPU, RAM, thermal, network, GPU, storage, battery, top apps) | Phase 2 (GPU/thermal/health best-effort) |
| Docker Containers card | Phase 5 (post-MVP, desain keamanan khusus) |
| Wellbeing tab, timeline, insight | Phase 3 (wellbeing) + Phase 4 (insights) |
| Relax Mode overlay + audio + timer | Phase 3 |
| Toast break reminder | Phase 3 (native notification + toast) |
| Design System tab | Dev-only (tidak masuk build rilis) |
| Simulator Auto-Hide / Sensor N/A / error retry | Dihapus dari produksi; test fixture/dev-only |
| Top Applications statis | Phase 2: proses nyata via `list_processes` |

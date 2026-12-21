# Phase 6 — Linux Readiness Report (Stabilization Tahap 1–5)

- **Tanggal:** 2026-12-20
- **Scope:** Tindak lanjut stabilisasi MVP Phase 1–4 dan kesiapan rilis Linux: pemulihan storage, lifecycle shutdown, probe foreground/compositor Linux, DST/timezone, scheduler stress, refresh data controls, kegagalan transparansi widget, screen time widget, reset timer Relax, test kontrak keamanan, notices, CI audit npm, dokumentasi, checklist manual, dan skrip benchmark.
- **Lingkungan lokal:** Linux (container `whoami`), kernel `Linux 7.0.0-48-generic`, Node.js `v22.14.0`, npm `10.9.2`, Rust `rustc 1.100.1 (20ddd0171 2026-11-25)`, Cargo `1.100.1`, Tauri CLI `2.13.1`, sesi `XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-0`, `DISPLAY=:0` (XWayland; **bukan** sesi X11 native dan **bukan** X11 tanpa compositor).
- **Catatan kejujuran:** Seluruh hasil di bawah adalah verifikasi lokal Linux (unit/integration/component test, build, clippy, fmt, audit npm). **Tidak ada eksekusi manual runtime desktop (`tauri dev` interaktif), tidak ada mesin Windows/macOS, tidak ada CI remote, tidak ada benchmark/soak aktual, dan tidak ada packaging** pada laporan ini. Gap tersebut tercantum eksplisit di bagian akhir; laporan ini **bukan** pernyataan lulus penuh Phase 6 atau sign-off MVP v0.1.0.

## Hasil Perintah Verifikasi (aktual)

| Pemeriksaan | Perintah | Hasil aktual |
|---|---|---|
| Pemeriksaan frontend lengkap | `npm run check` (`typecheck` + `lint` + `check:colors` + `test`) | **Lulus** — tsc tanpa error, ESLint bersih, scan warna token lulus, Vitest **9 file / 98 test lulus** |
| Build produksi frontend | `npm run build` | **Lulus** — `dist/index.html` 0.59 kB; `dist/assets/index-B9YLVSae.css` 50.07 kB (gzip 9.13 kB); `dist/assets/index-Di1YDJz6.js` 389.03 kB (gzip 109.52 kB); vite build 589 ms |
| Audit dependensi npm produksi | `npm audit --omit=dev` | **Lulus** — `found 0 vulnerabilities` |
| Format Rust | `cargo fmt --all -- --check` | **Lulus** (setelah `cargo fmt --all` merapikan file yang sempat belum terformat) |
| Clippy | `cargo clippy --workspace --all-targets --offline -- -D warnings` | **Lulus** — tanpa warning/error |
| Test Rust | `cargo test --workspace --offline` | **Lulus** — **182 test lulus, 0 gagal** (0 doc-test gagal) |
| Audit Rust (`cargo audit`/`cargo deny`) | — | **Belum dijalankan** — kedua tool tidak terpasang di lingkungan ini |
| SQLite CLI / tauri-driver | — | **Tidak terpasang** — verifikasi DB memakai test Rust `rusqlite` (bukan CLI); smoke WebDriver belum ada |

### Rincian Test Rust (182)

| Crate / target | Jumlah lulus | Catatan relevan |
|---|---:|---|
| `blay-core` unit | 37 | model, settings, batas retensi, theme, wellbeing config |
| `blay-core` `tests/time_dst.rs` | 1 | **baru:** hari DST 23 jam/25 jam, batas hari lokal, perubahan `TZ` |
| `blay-desktop` (`src-tauri`) unit | 29 | window/widget clamp, wellbeing runtime (termasuk `tracking_opt_out_never_calls_idle_or_dnd_monitors` dan Relax time/status), health (7 test termasuk cooldown per rule), visibility monitoring, allowlist command, validasi nama backup, DTO strict camelCase, logging cleanup |
| `blay-monitoring` unit | 13 | ring buffer, plan foreground/background, visibility, aggregator |
| `blay-monitoring` `tests/scheduler.rs` | 3 | termasuk stress rekonfigurasi 24 putaran (`slow_provider_reconfigurations_never_overlap_reads_and_shutdown_stops_timers`) |
| `blay-platform` unit | 10 | provider Linux, probe foreground/compositor/session, wellbeing monitor, battery health `energy_full_design`/`charge_full_design` |
| `blay-recommendations` `tests/engine.rs` | 20 | 6 rule, boundary, renormalisasi/coverage, determinisme, cooldown |
| `blay-storage` unit | 7 | DB, writer, seed, recovery helper |
| `blay-storage` `tests/migrations.rs` | 11 | fresh/incremental/idempotent/rollback |
| `blay-storage` `tests/phase2_storage.rs` | 12 | snapshot, rollup, retensi, window state, settings |
| `blay-storage` `tests/phase4_storage.rs` | 9 | hapus riwayat, backup/restore, retensi lanjutan, cooldown query |
| `blay-storage` `tests/recovery.rs` | 3 | **baru/terverifikasi:** DB korup dikarantina bertimestamp + `-wal`/`-shm`, tidak menimpa karantina lama, read-only/disk-full degraded in-memory |
| `blay-storage` `tests/repositories.rs` | 7 | repository, parameter binding, wellbeing sessions |
| `blay-wellbeing` unit | 19 | state machine, engine, break scheduler, RelaxTimer (termasuk reset/pause), split tengah malam |
| `blay-wellbeing` `tests/local_time.rs` | 1 | **baru:** akumulasi aktif lintas DST fall-back 25 jam, split dua hari lokal, perubahan `TZ` tidak menggandakan/menghilangkan durasi |
| **Total** | **182** | |

### Rincian Test Frontend (9 file, 98 test)

| File | Jumlah | Tambahan pada stabilisasi ini |
|---|---:|---|
| `src/windows/WidgetApp.test.tsx` | 18 | **4 baru:** screen time hari ini + event `wellbeing:update` live; status `Paused` saat tracking OFF; prioritas Screen/CPU/RAM/Battery pada lebar minimum 320; fallback kartu solid `data-composited="false"` + opacity 1 saat tanpa compositor |
| `src/windows/RelaxApp.test.tsx` | 7 | **1 baru:** Reset timer mengembalikan countdown ke durasi planned tanpa membuat `AudioContext`/memutar audio |
| `src/windows/DashboardApp.test.tsx` | 29 | **1 baru:** banner `recovered_from_corruption` (nama file karantina + DB bersih dibuat) dan `degraded_in_memory` (in-memory only + alasan) dapat di-dismiss; status healthy tidak menampilkan banner |
| `src/App.test.tsx` | 7 | **1 baru:** bootstrap widget meneruskan `initialWellbeing` dan `transparencySupported=false` ke `data-composited="false"` + screen time tampil |
| `src/test/securityConfig.test.ts` | 6 | **2 baru:** scan Rust produksi bebas `Command::new`/`std::process::Command`/`tokio::process::Command`; scan frontend sumber bebas `fetch(`, `XMLHttpRequest`, `WebSocket`, `EventSource`, `sendBeacon`, `dangerouslySetInnerHTML`, `eval(` |
| File lain (fixture/theme/relax/wellbeing/errors) | 31 | tidak berubah |
| **Total** | **98** | baseline Phase 4: 89 test → +9 test |

## Pemetaan Perubahan & Bukti

| Area / kriteria | Implementasi / perubahan | Bukti lokal |
|---|---|---|
| **AC-WELL-02** DST & zona waktu | `local_day_bounds` memakai waktu lokal; engine memakai monotonic ms untuk durasi; test integrasi `TZ` eksplisit (`EST5EDT,M3.2.0/2,M11.1.0/2`, `CET-1CEST,M3.5.0/2,M10.5.0/3`) di test binary terpisah; `chrono` hanya dev-dependency yang sudah ada di workspace/lockfile (tidak ada crate baru di `Cargo.lock`) | `blay-core/time_dst.rs`, `blay-wellbeing/local_time.rs` lulus; masing-masing menunggu cache TZ chrono ≥1 dtk |
| **AC-WELL-09** opt-out | Runtime tidak memanggil monitor idle/DND saat `tracking_enabled=false`; test unit di `wellbeing_runtime.rs` | Test `tracking_opt_out_never_calls_idle_or_dnd_monitors` lulus dalam 29 test `src-tauri` |
| **AC-CORE-11** rekonfigurasi scheduler | Task per grup dibatalkan/diganti lewat token; test stress 24 putaran + toggle visibility; concurrency baca ≤ 1 dan timer berhenti saat shutdown | `blay-monitoring/tests/scheduler.rs` lulus (3 test) |
| **AC-CORE-04** shutdown | `Lifecycle` memegang `CancellationToken`, monitor, dan `DbWriter`; `RunEvent::Exit` membatalkan token, menunggu flush monitor max 2 dtk, lalu menutup writer | Kompilasi/clippy/test lulus; **waktu shutdown end-to-end ≤2 dtk belum diukur manual** |
| **AC-DATA-03/04** DB korup / read-only | `DbWriter::open_with_recovery` + `quick_check`; karantina bertimestamp dengan penanganan `-wal`/`-shm` dan tabrakan nama; fallback SQLite in-memory; `bootstrap.storageStatus` + banner Dashboard yang bisa di-dismiss; `WidgetApp`/Relax/Health tetap berjalan | `blay-storage/tests/recovery.rs` (3) lulus; `DashboardApp.test.tsx` banner test lulus; **uji disk penuh/read-only nyata di OS belum** |
| **AC-DATA-05/06** refresh data controls | `delete_metrics_history` memanggil `publish_health_now` + `runtime.publish_update()`; `delete_notification_history` memanggil `publish_update` + `publish_health_now`; `delete_all_history`/`restore_backup` reset runtime + reconcile + refresh health; storage backup/restore sudah diuji | Test storage Phase 4 lulus; perubahan command lolos clippy/test; **belum ada integration test runtime Tauri/end-to-end IPC** |
| **AC-REC-06** cooldown Critical per rule | `CriticalCooldownTracker` menyimpan timestamp per `rule_id` di memori; fallback DB per kind hanya untuk rule yang belum terbit di sesi; CPU dan RAM (`System`) tidak saling menekan | Test unit `critical_cooldown_tracks_cpu_and_ram_rules_independently` di `src-tauri` lulus |
| **AC-WIDGET-01/09/11** screen time & transparansi | Widget menampilkan Screen (screen time/Paused), mendengarkan `wellbeing:update`; `blay-platform::transparency_supported()` Wayland=true, X11 = query `_NET_WM_CM_S<screen>`, no-display=false; `bootstrap` mengirim `transparencySupported`; widget `data-composited="false"` memicu CSS kartu solid opak; environment notes jujur | Test frontend Widget/App baru lulus; unit test probe platform lulus; **X11 tanpa compositor nyata belum diuji manual** |
| **AC-RELAX-04** reset timer | Tombol Reset timer tersedia saat sesi Relax ada; mengembalikan countdown ke `plannedSeconds` tanpa memulai audio; saat sudah selesai, memulai sesi break baru via `relax_session_start` | Test RelaxApp baru lulus; unit test `RelaxTimer::reset` lulus |
| **AC-MON-08 / Phase 3 Linux** battery health | `blay-platform/linux.rs` membaca `energy_full_design`/`charge_full_design` (fallback jujur bila tidak ada) | Test unit battery health lulus (bagian 10 test `blay-platform`) |
| **Keamanan statis** | Scan Rust produksi bebas pembuatan process; scan sumber frontend bebas API jaringan/dynamic HTML; CSP + capability + plugin restriction tetap diuji; `npm audit --omit=dev` ditambahkan ke CI frontend | `securityConfig.test.ts` (6 test) lulus; `npm audit` 0 vulnerability; CI workflow diperbarui |
| **Notices** | `THIRD_PARTY_NOTICES.md` dihasilkan dari `Cargo.lock` (489 crate registry) + `package-lock.json` (319 paket); lisensi diambil dari metadata build Linux dan metadata crates.io untuk target non-Linux yang tidak ada di cache offline; repository ditautkan bila tersedia (2 crate `libappindicator*` tidak mendeklarasikan repository → `—`) | File 883 baris, 489 baris crate + 319 baris npm; tidak ada lisensi `UNKNOWN`; **`cargo deny` belum memvalidasi kebijakan lisensi** |
| **Dokumentasi & checklist** | README diperbarui (Phase 1–4, keamanan, data/privacy/uninstall, batasan, roadmap); roadmap + arsitektur disesuaikan (cooldown per rule, status Phase 6); checklist manual Linux/Windows/macOS dan skrip benchmark Linux dibuat | File ada; `measure-linux.sh` lolos `bash -n` dan smoke-test terhadap proses `sleep` (bukan aplikasi); checklist **belum dieksekusi** |

## Bukti File yang Relevan

- `crates/blay-core/tests/time_dst.rs`, `crates/blay-wellbeing/tests/local_time.rs`
- `crates/blay-storage/tests/recovery.rs`, `src-tauri/src/lifecycle.rs`, `src-tauri/src/health.rs`
- `src-tauri/src/commands/data.rs`, `src-tauri/src/wellbeing_runtime.rs`, `src-tauri/src/window_manager.rs`
- `src-tauri/src/commands/bootstrap.rs`, `src-tauri/src/ipc/dto.rs`, `crates/blay-platform/src/{lib,foreground,linux,wellbeing}.rs`
- `src/windows/{WidgetApp,RelaxApp,DashboardApp}.tsx` + test masing-masing, `src/App.tsx` + test, `src/test/securityConfig.test.ts`
- `.github/workflows/ci.yml`, `README.md`, `docs/05-roadmap.md`, `docs/02-architecture.md`, `THIRD_PARTY_NOTICES.md`
- `tests/manual/checklist-{linux,windows,macos}.md`, `tests/benchmarks/measure-linux.sh`

## Gate yang Belum Terpenuhi / Belum Terverifikasi

1. **CI matrix 3 OS belum dieksekusi.** Workflow sudah memuat audit npm + fmt/clippy/test Rust dan matrix Ubuntu/Windows/macOS, tetapi repo bukan git/belum di-push; tidak ada hasil CI remote untuk dikutip.
2. **Build dan launch Windows/macOS nyata belum ada.** Provider battery/thermal/GPU/foreground/wellbeing di luar Linux masih `Unsupported`/`NotImplementedOnOs`; notifikasi native, tray, autostart, window/fullscreen, DPI/multi-monitor, dan exit behavior belum diverifikasi di kedua OS. Aplikasi belum boleh diklaim terverifikasi di Windows/macOS.
3. **Verifikasi manual Linux belum dijalankan:** GNOME Wayland interaktif (`tauri dev`), X11 native, X11 tanpa compositor, KDE/non-GNOME Wayland, lock/unlock/suspend/resume nyata, DND nyata, notifikasi native + aksi, audio WebView Relax terdengar, tray menu, autostart, single-instance, drag/resize native, always-on-top, multi-monitor/DPI, tampilan visual/a11y.
4. **Tidak ada test runtime Tauri end-to-end / WebDriver.** Command delete/backup/restore dan notifikasi Critical diuji di storage/unit/component dengan mock; `tauri-driver` tidak terpasang dan `tests/e2e/` masih kosong.
5. **Benchmark dan soak belum dijalankan.** RSS/CPU 10 menit (widget-only/tray-only), startup p95 10×, dashboard first open, transaksi DB steady-state, ukuran DB 24 jam, soak 72 jam, dan audio Relax 30 menit belum diukur. Skrip `measure-linux.sh` sudah diuji sintaks dan smoke-test `sleep`, belum terhadap aplikasi nyata (aplikasi tidak dijalankan dalam sesi ini).
6. **Audit dependensi Rust belum dijalankan** karena `cargo-audit`/`cargo-deny` tidak terpasang; `sqlite3` CLI juga tidak terpasang (inspeksi DB dilakukan lewat test `rusqlite`). `npm audit --omit=dev` bersih.
7. **Uji sandbox tanpa jaringan 30 menit + `lsof`/`ss`** belum dijalankan; yang ada adalah scan statis kode, CSP/capability test, dan audit dependensi npm. Klaim "tanpa egress" belum dibuktikan pada runtime nyata.
8. **Packaging & signing belum ada:** Linux `.deb`/AppImage, Windows installer, macOS `.app`/`.dmg`, signing/notarization, dan uji uninstall paket OS belum dibuat/diverifikasi.
9. **Acceptance criteria MVP belum ditandatangani**; waiver benchmark belum ada karena pengukuran belum dilakukan. Phase 5 (post-MVP) tidak boleh diklaim sebagai MVP dan belum dimulai.

## Kesimpulan

Otomasi lokal Linux untuk stabilisasi Tahap 1–5 **hijau** (`npm run check`, `npm run build`, `npm audit --omit=dev`, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace --offline` 182 lulus). Artefak kesiapan (notices, README/roadmap, checklist manual 3 OS, skrip benchmark, langkah CI audit) tersedia. Namun **Phase 6 belum lulus**: gate cross-platform, manual runtime, benchmark/soak, audit Rust, sandbox egress, packaging, dan sign-off masih terbuka dan wajib diselesaikan sebelum rilis v0.1.0 diklaim siap.

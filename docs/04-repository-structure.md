# 04 — Struktur Repository

- **Status:** Draft untuk persetujuan
- **Tanggal:** 2026-12-18
- **Catatan:** Saat ini hanya `docs/` yang berisi dokumen dan direktori kosong bertanda `.gitkeep` sebagai penanda struktur. Seluruh file kode di bawah dibuat pada Phase 1/2 setelah persetujuan.

---

## 1. Pohon Repository

```
blay.me/
├── README.md                         # Ringkasan proyek, status, cara build/test (diisi Phase 1)
├── .gitignore
├── .editorconfig
├── Cargo.toml                        # Virtual workspace: members = ["src-tauri", "crates/*"]
├── Cargo.lock                        # Di-commit
├── package.json                      # Frontend deps & scripts (Vite, TS, Tailwind, React, Vitest)
├── package-lock.json                 # Di-commit
├── tsconfig.json
├── vite.config.ts
├── index.html                        # Satu entry; window kind dipilih dari label/query
├── scripts/                          # check-hardcoded-colors.mjs (juga dipanggil test)
├── eslint.config.js                  # Aturan termasuk larangan warna hardcoded di luar src/theme
├── vitest.config.ts
├── docs/                             # Perencanaan & keputusan (sudah ada)
│   ├── 00-requirements-analysis.md
│   ├── 01-srs.md
│   ├── 02-architecture.md
│   ├── 04-repository-structure.md
│   ├── 05-roadmap.md
│   ├── 06-cross-platform-implementation.md
│   ├── 07-risks.md
│   ├── 08-mvp-acceptance-criteria.md
│   ├── adr/ADR-0001 … ADR-0012 + README.md
│   └── reports/                      # Laporan benchmark/audit (Phase 6)
├── src/                              # FRONTEND — React + TypeScript
│   ├── main.tsx                      # Mount root; memilih App berdasarkan window
│   ├── windowKind.ts                 # Deteksi label window: widget | main | relax
│   ├── windows/
│   │   ├── WidgetApp.tsx             # Entry widget (bundle ringan, tanpa Recharts)
│   │   ├── DashboardApp.tsx          # Lazy-loaded: sidebar + tabs
│   │   └── RelaxApp.tsx              # Lazy-loaded: fullscreen relax
│   ├── features/
│   │   ├── telemetry/
│   │   │   ├── useTelemetry.ts       # State dari event telemetry:update + hydrate get_snapshot
│   │   │   └── selectors.ts
│   │   ├── widget/
│   │   │   ├── CompactWidget.tsx
│   │   │   ├── useWidgetGeometry.ts  # drag/resize/opacity → command widget_set_geometry
│   │   │   └── WidgetActions.tsx
│   │   ├── overview/
│   │   │   ├── OverviewTab.tsx
│   │   │   ├── CpuCard.tsx · MemoryThermalCard.tsx · NetworkCard.tsx
│   │   │   ├── GpuCard.tsx · StorageCard.tsx · BatteryCard.tsx
│   │   │   ├── TopProcessesCard.tsx
│   │   │   └── HealthSummary.tsx     # HealthRing + breakdown dari recommendations
│   │   ├── wellbeing/
│   │   │   ├── WellbeingTab.tsx
│   │   │   ├── ScreenTimeCard.tsx · FocusCard.tsx · BreakCard.tsx
│   │   │   ├── ActivityTimeline.tsx
│   │   │   ├── WeeklyChart.tsx       # Recharts (lazy)
│   │   │   └── BreakReminderToast.tsx
│   │   ├── relax/
│   │   │   ├── RelaxView.tsx
│   │   │   ├── scenes.tsx            # SVG prosedural 5 scene
│   │   │   ├── audio/
│   │   │   │   ├── ambientEngine.ts  # Web Audio procedural + lifecycle
│   │   │   │   └── ambientEngine.test.ts
│   │   │   └── RelaxControls.tsx · RelaxTimer.ts
│   │   ├── recommendations/
│   │   │   ├── useRecommendations.ts
│   │   │   ├── ScoreBreakdown.tsx
│   │   │   └── InsightCards.tsx
│   │   ├── settings/
│   │   │   ├── SettingsTab.tsx
│   │   │   ├── ThemePicker.tsx       # preview kartu warna & surface
│   │   │   ├── WidgetSettings.tsx · MonitoringSettings.tsx
│   │   │   ├── WellbeingSettings.tsx · PrivacySettings.tsx
│   │   │   └── CapabilityList.tsx
│   │   └── processes/useProcesses.ts
│   ├── theme/
│   │   ├── tokens.css                # SATU-SATUNYA tempat literal warna (9 blok token)
│   │   ├── themes.ts                 # metadata preset (id, label, color, surface) — tanpa warna literal
│   │   ├── ThemeProvider.tsx         # set data-color/data-surface, listen theme:changed
│   │   └── theme.test.ts             # kelengkapan token, kontras, scan hardcoded color
│   ├── components/ui/
│   │   ├── BlayLogo.tsx · Card.tsx · ProgressTrack.tsx · Sparkline.tsx
│   │   ├── StatusBadge.tsx · ToggleSwitch.tsx · IconButton.tsx
│   │   ├── ChartContainer.tsx        # lazy wrapper Recharts (hanya dashboard)
│   │   └── states/                   # Loading, Empty, ErrorState, UnavailableState
│   ├── lib/
│   │   ├── ipc/
│   │   │   ├── commands.ts           # wrapper invoke bertipe untuk setiap command
│   │   │   ├── events.ts             # subscribe typed events
│   │   │   ├── types.ts              # tipe payload mirror dari Rust (kontrak)
│   │   │   └── errors.ts
│   │   ├── format.ts                 # durasi, byte, suhu, kecepatan, angka tabular
│   │   ├── store.ts                  # external store kecil (useSyncExternalStore)
│   │   └── visibility.ts             # pause saat hidden / reduced motion
│   ├── assets/                       # (kosong/minim; ikon UI dari lucide-react)
│   └── test/                         # setup Vitest + RTL, fixtures UI berlabel TEST
├── src-tauri/                        # TAURI 2 APP SHELL (Rust binary crate)
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json               # identifier, CSP, window default, bundle config
│   ├── capabilities/
│   │   ├── widget.json               # izin minimal untuk window widget
│   │   ├── main.json                 # izin minimal untuk dashboard
│   │   └── relax.json                # izin minimal untuk relax
│   ├── icons/                        # ikon aplikasi & tray (format Tauri)
│   ├── src/
│   │   ├── main.rs                   # entry → blay_desktop_lib::run()
│   │   ├── lib.rs                    # builder, setup, plugin registration, single-instance
│   │   ├── app_state.rs              # wiring engine, channel, cancellation, config
│   │   ├── logging.rs                # tracing + rolling file, retensi lokal
│   │   ├── windows/
│   │   │   ├── mod.rs · manager.rs   # WindowManager, hidden_reasons, display mode, geometry
│   │   │   ├── widget.rs · dashboard.rs · relax.rs
│   │   │   └── tray.rs               # menu tray & status
│   │   ├── commands/
│   │   │   ├── mod.rs
│   │   │   ├── bootstrap.rs · settings.rs · theme.rs · telemetry.rs
│   │   │   ├── wellbeing.rs · health.rs · data.rs · window.rs
│   │   │   └── validation.rs         # helper validasi & allowlist label window
│   │   ├── ipc/
│   │   │   ├── events.rs             # EventPublisher (coalesced, visibility-aware)
│   │   │   └── dto.rs                # DTO serde untuk frontend (deny_unknown_fields)
│   │   ├── platform_integration.rs   # autostart, notifications (plugin resmi, capability ketat)
│   │   └── lifecycle.rs              # suspend/resume, shutdown flush
│   └── tests/                        # integration test command/state (bila tidak di crate)
├── crates/                           # LIBRARY CRATES (Rust workspace)
│   ├── blay-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs · error.rs · time.rs
│   │       ├── model/                # telemetry.rs, wellbeing.rs, recommendation.rs, theme.rs, settings.rs
│   │       ├── ports/                # system_provider.rs, idle.rs, session.rs, foreground.rs, clock.rs, repository.rs
│   │       └── capability.rs         # Capability, UnavailabilityReason
│   ├── blay-platform/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs                # pemilihan provider via #[cfg(target_os)]
│   │       ├── contract_tests.rs     # helper test kontrak provider (dipakai tiap OS)
│   │       ├── linux/                # mod.rs, cpu.rs, memory.rs, network.rs, disk.rs, battery.rs,
│   │       │                         # thermal.rs, gpu.rs, processes.rs, idle_x11.rs, idle_mutter.rs,
│   │       │                         # session_logind.rs, fullscreen_x11.rs, session_env.rs
│   │       ├── windows/              # mod.rs, power.rs, battery.rs, thermal.rs, processes.rs,
│   │       │                         # idle.rs, session.rs, fullscreen.rs, gpu.rs
│   │       ├── macos/                # mod.rs, battery.rs, thermal_smc.rs, processes.rs,
│   │       │                         # idle.rs, session.rs, fullscreen.rs, gpu.rs
│   │       └── util/                 # parsing sysfs/proc aman, unit conversion, rate limiter
│   ├── blay-storage/
│   │   ├── Cargo.toml
│   │   ├── migrations/
│   │   │   ├── 0001_init.sql
│   │   │   └── (migrasi berikutnya)
│   │   ├── src/
│   │   │   ├── lib.rs · db.rs        # open, pragma, quick_check, writer thread, reader
│   │   │   ├── migrator.rs
│   │   │   ├── repo/                 # backup.rs, data_control.rs, metrics.rs, settings.rs,
│   │   │   │                         # themes.rs, wellbeing.rs, window_state.rs
│   │   │   ├── retention.rs · backup.rs
│   │   │   └── time_bucket.rs        # bucket menit/jam/hari lokal
│   │   └── tests/                    # migrations.rs, repositories.rs, phase2_storage.rs, phase4_storage.rs
│   │   └── src/seed.rs               # seed 9 theme built-in
│   ├── blay-monitoring/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs · cadence.rs · scheduler.rs · ring_buffer.rs · aggregator.rs · publisher.rs
│   │       └── tests/                # scheduler paused-time, dedupe, background cadence
│   ├── blay-wellbeing/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs · state_machine.rs · engine.rs · screen_time.rs
│   │       ├── focus.rs · break_scheduler.rs · daily.rs · timeline.rs
│   │       └── tests/                # transisi, idle edge, gap/suspend, DST, rollup
│   └── blay-recommendations/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs · input.rs · output.rs · rules.rs · scoring.rs · thresholds.rs
│           └── tests/engine.rs       # boundary, coverage/renormalisasi, determinisme, rate limit
├── tests/                            # TEST LINTAS CUTTING (non-Rust-unit)
│   ├── e2e/                          # smoke WebDriver (tauri-driver; Linux/Windows) — Phase 6
│   ├── benchmarks/                   # skrip ukur RSS/CPU/DB/startup + template laporan
│   ├── manual/                       # checklist per OS: multi-monitor, Wayland/X11, sleep/resume, izin
│   └── fixtures/                     # snapshot/telemetry contoh — BERLABEL TEST FIXTURE
├── assets/
│   ├── icons/                        # sumber ikon aplikasi/tray
│   └── art/                          # (opsional) SVG statis; scene Relax tetap prosedural di kode
├── scripts/                          # helper build/benchmark/audit (bukan runtime)
└── .github/workflows/
    ├── ci.yml                        # matrix lint, test, audit, build check
    └── release.yml                   # (Phase 6) packaging artifacts
```

---

## 2. Tanggung Jawab & Aturan Batas

| Lokasi | Boleh tahu | Tidak boleh tahu |
|---|---|---|
| `src/` (frontend) | Kontrak IPC (types mirror), token tema, state UI | API OS, filesystem, SQL, network |
| `src-tauri/` | Tauri, semua crate engine, window/tray/capability | Logika domain mendalam (delegasikan ke engine) |
| `crates/blay-*` | `blay-core`, library umum | Tauri, API OS (kecuali `blay-platform`), React |
| `crates/blay-platform` | API OS, crate adapter (`sysinfo`, dll.) | Tauri, SQLite, logika rekomendasi/UI |
| `crates/blay-storage` | `rusqlite`, SQL, `blay-core` | Tauri, API OS, UI |

- **Tidak ada file monolitik.** Target pedoman: modul < ~400 baris; komponen React fokus satu tanggung jawab; logic non-UI dipisah ke hook/selector/lib.
- **Nama file:** Rust `snake_case`; komponen React `PascalCase.tsx`; hook `useXxx.ts`; test berdampingan `*.test.ts(x)` untuk frontend dan `#[cfg(test)]`/`tests/` untuk Rust.
- **Kontrak IPC** didefinisikan sekali di Rust (`dto.rs`) dan dicerminkan di `src/lib/ipc/types.ts`; test integrasi/kesamaan nama field (atau codegen ringan di Phase 1 bila disepakati) mencegah drift.
- **Fixture test** selalu berada di `tests/`/`src/test/` dan tidak pernah diimpor oleh kode produksi (dicek dengan aturan lint/CI grep).

---

## 3. Konfigurasi & Tooling yang Direncanakan

| File | Isi |
|---|---|
| `Cargo.toml` (root) | Virtual workspace, profil rilis (LTO/opt-level/size), shared dependency versions |
| `src-tauri/Cargo.toml` | Dependency Tauri 2, plugin resmi minimal (notification, autostart, single-instance), crate workspace path |
| `package.json` | React, React DOM, `@tauri-apps/api`, Tailwind, lucide-react, recharts; dev: vite, TS, vitest, RTL, eslint |
| `tauri.conf.json` | identifier `me.blay.desktop` (D-06), CSP ketat, bundle targets, window default tanpa membuat dashboard otomatis |
| `capabilities/*.json` | izin minimal per window (ADR-0009) |
| `eslint.config.js` | aturan `no-restricted-syntax`/plugin untuk melarang literal warna, `dangerouslySetInnerHTML`, `fetch`/XHR |
| `.github/workflows/ci.yml` | matrix 3 OS: fmt, clippy -D warnings, cargo test, cargo audit/deny, tsc, eslint, vitest, build check |
| `.gitignore` | `node_modules/`, `dist/`, `target/`, `src-tauri/gen/`, `*.db*`, `.DS_Store`, laporan benchmark besar (kecuali ringkasan) |

**Tidak direncanakan untuk MVP:** plugin SQL/FS/Shell/HTTP di frontend, auto-updater plugin, crash reporter eksternal, state management library berat (store kecil memakai `useSyncExternalStore` cukup), ORM.

---

## 4. Status Struktur Saat Ini

Pembaruan 2026-12-18 (Phase 1):

- `docs/` — perencanaan, ADR, dan `docs/reports/phase-1-verification.md`.
- `src/` — skeleton React/TS: token tema 9 kombinasi (`src/theme/tokens.css`), `themes.ts`, `ThemeProvider`, `ThemePicker`, `DashboardApp`, `useBootstrap`, wrapper IPC, test Vitest (termasuk kontrak keamanan).
- `src-tauri/` — `tauri.conf.json` (CSP ketat, identifier `me.blay.desktop`), capability minimal per window, ikon, logging lokal, `AppState`, command `bootstrap` & `set_theme` dengan validasi label window.
- `crates/blay-core` — model `SensorValue`, `UnavailabilityReason`, `ThemeId`, `Theme`, `WindowKind`, `Capability`, port `SystemProvider` & `Clock`, unit test.
- `crates/blay-storage` — `0001_init.sql`, migrator SQL tertanam, seed 9 tema, repository settings & themes, test migrasi/rollback/persistensi.
- `crates/blay-platform`, `blay-monitoring`, `blay-wellbeing`, `blay-recommendations` — placeholder crate dengan batas modul; dependency `blay-core` ditambahkan saat implementasi masing-masing phase agar tidak ada dependency menganggur.
- `scripts/` — `check-hardcoded-colors.mjs`; `.github/workflows/ci.yml` — matrix frontend + Rust Linux/Windows/macOS.
- Catatan tooling: Tailwind CSS v4 memakai konfigurasi CSS-first (`@import "tailwindcss"` di `src/styles.css`); `tailwind.config.ts` tidak dibuat karena tidak diperlukan.
- Belum ada commit git / push remote; CI matrix belum dieksekusi. Fitur Phase 2–4 belum ada.

Pembaruan 2026-12-20 (Phase 2–3):

- `crates/blay-platform` — provider Linux (sysinfo + sysfs/hwmon/drm/power_supply), fullscreen X11 EWMH, monitor wellbeing Linux (X11 MIT-SCREEN-SAVER, GNOME Wayland Mutter IdleMonitor, GNOME/logind lock & `PrepareForSleep`, DND best-effort); non-Linux memakai fallback `Unsupported*`/`SysinfoProbe` bersama.
- `crates/blay-monitoring` — scheduler, ring buffer, agregator menit + rollup jam/harian; `blay-storage` — migrasi 0002 `window_state`, repo settings/themes/window/monitoring/retention/wellbeing.
- `crates/blay-wellbeing` — state machine, engine akumulasi aktif, break scheduler, `RelaxTimer` (bukan placeholder).
- `src-tauri/src` — `window_manager.rs`, `tray.rs`, `monitoring.rs`, `settings_service.rs`, `wellbeing_runtime.rs`, `lifecycle.rs`; command Phase 2–3 di `commands/` (wellbeing termasuk focus/relax); capability `widget.json`/`main.json`/`relax.json` hanya event listen/unlisten.
- `src/` — `windows/WidgetApp.tsx` + `DashboardApp.tsx` + `RelaxApp.tsx`, `features/dashboard/*` (Overview, Settings, WellbeingPanel), `features/wellbeing/*` (ToastHost), `features/relax/*` (RelaxScenes, scenes, audio), `hooks/*` (useBootstrap, useTelemetry, useSettings, useWindowManager, useWellbeing), `components/ui/*`; chart wellbeing adalah SVG kustom (Recharts tidak dipakai).
- `docs/reports/` — `phase-1-verification.md`, `phase-2-verification.md`, `phase-3-verification.md`.
- `tests/benchmarks`, `tests/e2e`, `tests/manual` masih kosong; gap verifikasi lintas OS/manual terdokumentasi di laporan phase.

Pembaruan 2026-12-20 (Phase 4):

- `crates/blay-recommendations` — rule engine murni (tanpa IO/clock): 6 rules (`cpu_sustained_high`, `ram_dominant_process`, `thermal_high`, `storage_near_full`, `battery_info`, `wellbeing_break_due`), threshold table, sub-score, weighted score + renormalisasi, coverage threshold 60%, kategori status, disclaimer, dan `notifiable_criticals` (cooldown 15 menit per rule); test di `tests/engine.rs`.
- `crates/blay-storage` — `repo/data_control.rs` (hapus metrics/notifications/semua history dengan hitungan & preservasi settings/tema/wellbeing), `repo/backup.rs` (`VACUUM INTO` + atomic rename, validasi `quick_check` + tabel wajib, restore via online backup API, migrasi maju, prune 7 terbaru), `repo/metrics.rs` (`persist_health_evaluation`, retensi notifications/activity, `last_critical_notification_ts`), test `tests/phase4_storage.rs`.
- `src-tauri/src` — `health.rs` (build input dari telemetry/wellbeing, evaluasi, task tick 5 dtk, persist ≤60 dtk, emit `health:update` ke main terlihat, notifikasi Critical + cooldown), `commands/health.rs`, `commands/data.rs` (deletion, backup, list, restore + validasi nama file), wiring DTO di `ipc/dto.rs` dan allowlist command main-only; `wellbeing_runtime.rs` menambah `break_schedule()`.
- `src/` — `lib/ipc/types.ts` (tipe Phase 4 + field retensi notifications/activity), `commands.ts`, `events.ts` (`listenHealthUpdate`), `lib/health.ts`, `hooks/useHealth.ts`, `features/health/HealthSummary.tsx`, `features/health/InsightCards.tsx`, `features/dashboard/DataControls.tsx`, integrasi ke `OverviewPanel`, `WellbeingPanel`, `SettingsPanel`, `DashboardApp`, `useSettings.adoptSettings`; fixture Phase 4 di `src/test/fixtures.ts`; test komponen/IPC di `src/windows/DashboardApp.test.tsx`.
- `docs/reports/` — `phase-4-verification.md`.
- Gap verifikasi runtime/manual, lintas OS, dan audit dependensi terdokumentasi di `docs/reports/phase-4-verification.md`.

Pembaruan 2026-12-20 (stabilisasi Tahap 1–5 / Phase 6 Linux readiness):

- `crates/blay-storage` — `open_with_recovery` + `StorageHealth`, karantina korup bertimestamp (`-wal`/`-shm`), fallback in-memory degraded; test `tests/recovery.rs`.
- `crates/blay-core/tests/time_dst.rs`, `crates/blay-wellbeing/tests/local_time.rs` — test integrasi DST/perubahan `TZ` eksplisit.
- `crates/blay-platform` — probe compositor/transparency + environment notes, battery health `*_full_design`; `src-tauri/src/lifecycle.rs` shutdown token + timeout 2 dtk; `health.rs` cooldown per rule; `commands/data.rs` refresh wellbeing/health setelah hapus riwayat.
- `src/` — widget Screen Time + fallback solid `data-composited`, Relax Reset timer, banner storage status di Dashboard, test komponen/IPC tambahan, scan keamanan statis anti-process/anti-network di `src/test/securityConfig.test.ts`.
- `docs/` — `reports/phase-6-linux-readiness.md`; `THIRD_PARTY_NOTICES.md`; `tests/manual/checklist-{linux,windows,macos}.md`; `tests/benchmarks/measure-linux.sh`; CI frontend menjalankan `npm audit --omit=dev`. `tests/e2e/` masih kosong; gap manual/lintas OS/benchmark/audit Rust/packaging terdokumentasi di laporan Phase 6.

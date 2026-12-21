# ADR-0003 — Modular Cargo Workspace & Ports/Adapters

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS §2, PORT-02, MAINT-01..03, aturan proyek §14

## Context

Proyek harus menghindari satu file/crate besar. Domain (monitoring, wellbeing, rekomendasi, storage, platform) harus dapat diuji tanpa Tauri, tanpa window, dan tanpa OS nyata (dengan fake provider & fake clock). Kode OS-spesifik juga harus terisolasi agar perubahan pada satu OS tidak merusak OS lain dan dapat diuji dengan `#[cfg(target_os)]`.

## Decision

**Cargo workspace** di root repository dengan anggota `crates/*` dan `src-tauri`:

| Crate | Tanggung jawab | Dependensi internal |
|---|---|---|
| `blay-core` | Model domain (`TelemetrySnapshot`, `SensorValue<T>`, `UnavailabilityReason`, wellbeing state, `Recommendation`, `HealthScore`, `ThemeId`, `SettingKey`), definisi port (`SystemProvider`, `IdleDetector`, `SessionMonitor`, `ForegroundMonitor`, `Clock`, `DbHandle`/repository traits), error (`AppError`, `ErrorCode`), capability types. Tanpa dependensi OS/Tauri/DB. | — |
| `blay-platform` | Implementasi `SystemProvider` dkk.: `LinuxProvider`, `WindowsProvider`, `MacOSProvider`; helper parsing file/sysfs, akses API OS; capability probe. | `blay-core` |
| `blay-storage` | Implementasi SQLite dari port persistensi: migrations, repositori (settings, themes, snapshots, daily, activity, break, focus, notifications), DbWriter thread, retention, backup. | `blay-core` |
| `blay-monitoring` | Scheduler polling, cadence, ring buffer, agregator, orkestrasi provider, publishing snapshot ke channel. | `blay-core` |
| `blay-wellbeing` | State machine wellbeing, screen time, break scheduler, focus session, timeline/statistik, opt-out. | `blay-core` |
| `blay-recommendations` | Rule engine murni, threshold, scoring & breakdown, rate limit. | `blay-core` |
| `src-tauri` | Composition root: Tauri builder, window manager, tray, autostart, notifications, IPC commands, validasi, event publisher, logging, config. | semua crate di atas |

**Aturan dependensi:**
- Panah dependensi hanya menuju `blay-core` (tidak ada saling ketergantungan antar engine).
- `src-tauri` adalah satu-satunya crate yang bergantung pada `tauri`.
- Hanya `blay-platform` yang boleh memuat `#[cfg(target_os = ...)]` dan API OS langsung.
- Engine menerima port sebagai generic/trait object dan waktu sebagai abstraksi `Clock`/interval yang dapat di-fake untuk test.
- Frontend mengikuti struktur feature-sliced (`src/features/*`, `src/theme`, `src/lib/ipc`, `src/components/ui`, `src/windows/*`) — detail di `04`.

## Consequences

**Positif**
- Engine dapat diuji dengan fake provider, fake clock, dan SQLite in-memory/temp file di CI tanpa perlu layar.
- Batas kepemilikan jelas; menambah OS/feature tidak mengubah domain.
- Waktu kompilasi incremental lebih baik karena perubahan UI/Tauri tidak selalu mengompilasi ulang engine.
- Memenuhi pemisahan yang diminta (system, monitoring, wellbeing, recommendations, storage, platform providers).

**Negatif / risiko**
- Lebih banyak crate & file boilerplate; perlu disiplin agar tidak membuat abstraksi berlebihan (hindari trait untuk hal yang hanya satu implementasi dan tidak diuji).
- Perlu menjaga `blay-core` tetap bebas Tauri; review/CI `cargo tree -i tauri` untuk memastikan.
- Versioning internal workspace sederhana (path dependency, versi seragam).

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| Satu crate `src-tauri` dengan modul `system/`, `monitoring/` | Tidak memaksa batas dependensi; engine mudah tidak sengaja bergantung pada Tauri/OS; test lebih sulit. |
| Satu crate per OS (`blay-linux`, `blay-windows`, `blay-macos`) | Duplikasi tipe domain; justru mempersulit konsistensi kontrak. |
| Dynamic plugin/loading | Tidak diperlukan; menambah kompleksitas & attack surface. |
| Microservices/daemon terpisah | Berlebihan untuk aplikasi desktop lokal; menambah IPC & packaging. |

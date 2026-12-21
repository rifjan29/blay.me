# Phase 2 Verification Report

- **Tanggal:** 2026-12-20
- **Scope:** Phase 2 — Desktop Core (tray, window lifecycle, display mode, single-instance, autostart, notifikasi), widget, tema live + System mode, monitoring inti nyata, agregasi/retensi SQLite, Settings/Overview.
- **Lingkungan lokal:** Linux (container `whoami`), Node.js v22.14.0, npm 10.9.2, Rust 1.100.1, Tauri CLI 2.13.1. Sesi desktop: `XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-0`, `DISPLAY=:0` (XWayland; **bukan** sesi X11 native).
- **Catatan kejujuran:** Semua verifikasi di bawah dijalankan di **Linux + GNOME Wayland**. Windows/macOS belum di-build atau dijalankan di mesin nyata maupun CI remote; verifikasi manual X11 native, multi-monitor, drag/resize native, tray/notifikasi interaktif, dan transparansi tanpa compositor belum dilakukan. Phase 2 **belum memenuhi seluruh exit criteria**; gap dirinci di bagian akhir.

## Hasil Perintah

| Pemeriksaan | Perintah | Hasil |
|---|---|---|
| TypeScript | `npm run typecheck` (bagian dari `npm run check`) | lulus |
| ESLint | `npm run lint` | lulus |
| Scan warna hardcoded | `npm run check:colors` | lulus — token terpusat di `src/theme/tokens.css` |
| Test frontend | `npm run test` | lulus — 7 file test, 65 test |
| Build frontend | `npm run build` | lulus — `dist/` terbentuk (JS ~296.93 kB / gzip 88.54 kB, CSS ~42.48 kB / gzip 8.02 kB) |
| Format Rust | `cargo fmt --all -- --check` | lulus |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | lulus tanpa warning |
| Test Rust | `cargo test --workspace` | lulus — 105 test (lihat rincian di bawah) |
| Smoke desktop | `npm run tauri dev` (background; smoke bukti ±95 dtk + smoke final 40 dtk setelah edit terakhir; proses tidak tersisa) | aplikasi terkompilasi dan berjalan; log `retention maintenance completed` lalu `blay.me initialized version="0.1.0"` pada 02:30:25/26 UTC dan smoke final 02:33:50 UTC |
| Audit npm produksi | `npm audit --omit=dev` | 0 vulnerability (dijalankan sebelumnya pada rangkaian Phase 2) |
| Audit dependensi Rust | `cargo audit` / `cargo deny` | belum dijalankan — tool tidak terpasang |

### Rincian Test Rust (105)

| Crate | Jumlah | Cakupan utama |
|---|---:|---|
| `blay-core` | 34 | model sensor/unavailable, batas setting & interval, theme/window, hidden reason, clamp geometri widget/dashboard multi-monitor + DPI 150%, `unix_now`, serialisasi |
| `blay-storage` | 30 | migrasi 0001–0002 (fresh, incremental, idempotent, rollback, tolak masa depan), seed 9 tema, transaksi atomik tema+System mode, settings, `window_state`, retensi, single-writer queue penuh, upsert menit + rollup jam/harian, unavailable disimpan NULL |
| `blay-platform` | 8 | parsing battery/rasio, `sysinfo` probe, session classification Wayland/X11/headless, kontrak provider/foreground |
| `blay-monitoring` | 16 | plan foreground/background + batas minimum, scheduler (cancel/interval/ganti visibility), agregator menit/rollup, ring buffer fixed-size |
| `blay-desktop` | 17 | allowlist aksi window per label, DTO camelCase + `deny_unknown_fields`, clamp ukuran fisik widget, perbandingan layout monitor, visibilitas publisher, logging cleanup |
| `blay-wellbeing`, `blay-recommendations` | 0 | placeholder Phase 3/4 — sengaja belum ada fitur |
| **Total** | **105** | |

### Rincian Test Frontend (65)

- `WidgetApp.test.tsx` (12): nilai live vs Pending vs N/A beralasan; klik badan membuka dashboard; drag tidak membuka dashboard; klik dari gesture drag ditekan tanpa memblokir klik berikutnya; opacity & lebar via `widget_set_geometry`; preset Compact/Standard/Wide + toggle always-on-top; tombol Expand/Relax/Hide lewat Rust; `start_resize_right` tidak membuka dashboard; error telemetry/window dapat di-dismiss; opacity diterapkan sebagai CSS alpha.
- `DashboardApp.test.tsx` (11): kartu real readings + Pending/N/A; grafik series; Top Processes nyata dengan nama ter-escape dan N/A beralasan; buka langsung `?view=settings`; error window + `minimize_to_widget`; Quit fallback di Settings; 9 kombinasi tema live; `update_setting` untuk display mode/interval; `widget_set_geometry`; test notification; capabilities + catatan sesi.
- `ThemeProvider.test.tsx` (5), `theme.test.ts` (4), `App.test.tsx` (6), `errors.test.ts` (3), `securityConfig.test.ts` (4): apply live, persist gagal tidak mengubah tema, System mode live + persist, 9 token lengkap/kontras, penolakan tema tak dikenal, scan literal warna, CSP/identifier/capability.

## Bukti Runtime Lokal

Log `~/.local/share/me.blay.desktop/logs/blay.log.2026-12-20`:

```text
2026-12-20T02:30:25.690110Z  INFO blay_desktop_lib::monitoring: retention maintenance completed snapshots_deleted=0 hourly_deleted=0 daily_deleted=0
2026-12-20T02:30:26.228709Z  INFO blay_desktop_lib: blay.me initialized version="0.1.0" database=/home/whoami/.local/share/me.blay.desktop/blay.db
```

Database SQLite lokal diperiksa read-only setelah aplikasi berjalan (±95 dtk):

- `schema_migrations`: 2 versi (`initial schema`, `window state`); `themes`: 9 baris; `settings`: `theme.active_id = "dark:glass"`, `theme.follow_system = "false"`.
- `window_state`: 1 baris `widget` tersimpan (`475×92` physical, monitor `0x0800`, skala 1.0) — geometri widget berhasil dipersist.
- `system_snapshots`: 2 baris (baris 1 dari smoke sebelumnya; baris 2 dari smoke ini):
  - `ts = 1797733800` (bucket menit 09:30 UTC), CPU `13.72%`, RAM `3.629.689.515 / 7.562.223.616` byte, disk `126.901.350.400 / 250.836.963.328` byte, baterai `54.33%` dengan `battery_charging = 1`, jaringan rx `27.318` B/s / tx `42.564` B/s, uptime `2.451` dtk, suhu `59.14 °C`, fan `4.579 RPM`.
  - `extra_json` mencatat sample count nyata per grup (`battery 3, cpu_ram 18, gpu 7, network 12, storage 2, system 2, thermal 7`) dan alasan unavailable (`battery_health: not_supported`, `gpu: not_supported`, `gpu_temperature: not_supported`); kolom GPU/temperature bernilai `NULL`, **bukan 0**.
- `hourly_statistics`: 1 baris rollup; `daily_statistics`: 1 baris untuk `2026-12-20`. Kolom wellbeing/health di `daily_statistics` masih nilai default karena engine Phase 3/4 belum ada — tidak diklaim sebagai data nyata.
- `npm run tauri dev` mencetak peringatan non-fatal dari library sistem (`libayatana-appindicator is deprecated`, satu `Gtk-CRITICAL gtk_widget_get_scale_factor`); proses tetap berjalan sampai dihentikan timeout dan tidak ada proses tersisa setelahnya.

> Catatan: smoke pertama sempat memicu rebuild otomatis karena edit `lib.rs` saat watcher aktif; bukti snapshot di atas diambil setelah rebuild selesai. Smoke final 40 dtk setelah edit terakhir (`settings_service` rollback) kembali memulai aplikasi dengan sukses (log 02:33:50 UTC) dan tidak meninggalkan proses. Tidak ada observasi visual manual (klik/screenshot) yang diklaim dari sesi ini.

## Checklist Exit Criteria

| Kriteria | Status | Bukti / catatan |
|---|---|---|
| Data CPU/RAM/storage/battery/network/uptime nyata di Linux | **Terverifikasi lokal** | Snapshot DB di atas; thermal/fan juga nyata; GPU `N/A not_supported` di host ini |
| Windows/macOS contract/build check | **Belum terpenuhi** | Belum di-build/diuji; CI matrix belum dieksekusi; provider non-Linux hanya `sysinfo` bersama, battery/thermal/GPU/foreground `NotImplementedOnOs` |
| Tidak ada polling dari frontend; satu scheduler; interval berubah tanpa task ganda | **Terimplementasi + test** | Frontend hanya `get_telemetry` sekali + listen `telemetry:update`; test scheduler/plan/allowlist; stress 20× perubahan tidak diuji runtime |
| Event telemetri tidak dikirim ke window tersembunyi | **Terimplementasi + unit test** | Publisher memilih `main`/`widget` hanya jika visible; test `visibility_from_windows`; belum ada perekaman event runtime untuk membuktikan nol event ke hidden webview |
| Widget WIDGET-01..11 | **Sebagian** | Lihat tabel widget di bawah |
| Tema live, tersimpan setelah restart, tanpa flash | **Terimplementasi + test frontend** | 9 tema + System mode; persist SQLite; cache pra-paint + `useLayoutEffect`; pembacaan visual flash setelah restart tidak direkam manual |
| DB ≤2 transaksi/menit steady-state; ukuran DB 24 jam | **Desain + integration test; belum diukur runtime 24 jam** | Satu upsert menit + rollup dalam satu transaksi per menit (test); smoke ±95 dtk tidak mengukur penghitung transaksi atau ukuran 24 jam |
| Fallback platform/compositor terdokumentasi; tidak crash | **Sebagian** | Catatan sesi Wayland ditampilkan di Settings; tray gagal tidak membuat aplikasi berhenti (Quit fallback di Settings); Wayland fullscreen `Unsupported`; X11 tanpa compositor belum diuji; peringatan GTK non-fatal teramati |

### Status Widget (WIDGET-01..11)

| ID | Status lokal | Catatan |
|---|---|---|
| WIDGET-01 | **Sebagian** | Menampilkan CPU/RAM/Disk/Battery/Net + tombol Expand/Relax/Hide; **screen time belum ada (Phase 3)** |
| WIDGET-02 | Terimplementasi; manual belum | `start_dragging` via Rust; persist `window_state`; posisi absolut Wayland tidak diklaim |
| WIDGET-03 | Terimplementasi + test frontend | Slider 320–640, preset 370/475/560, persist; `start_resize_right` teruji sebagai command frontend; drag native belum diverifikasi manual |
| WIDGET-04 | Terimplementasi + test frontend | Opacity 60–100% dipersist dan diterapkan sebagai CSS alpha; Tauri 2.13 tidak punya `set_opacity` native untuk webview |
| WIDGET-05 | Terimplementasi; manual belum | Hide via command/tray; Show dari tray mengembalikan widget |
| WIDGET-06 | Terimplementasi + test frontend | Klik badan membuka dashboard; drag dan tombol/handle tidak; manual belum |
| WIDGET-07 | Terimplementasi; verifikasi OS belum | Publisher tidak memanggil fokus/raise; tidak ada log fokus OS 5 menit |
| WIDGET-08 | Logika + unit test | Clamp/restore multi-monitor & DPI; uji manual multi-monitor belum |
| WIDGET-09 | Terimplementasi untuk X11; Wayland `Unsupported` | `FullscreenMonitor` EWMH X11 ada; di Wayland (sesi uji) mengembalikan `NotSupported` sehingga Auto-hide tidak menyembunyikan widget; belum diuji manual di X11 |
| WIDGET-10 | Terimplementasi + unit test | Telemetri hanya ke window terlihat; tidak ada timer/animasi UI; belum ada integration test runtime hitungan event (catatan: `settings:changed`/`theme:selection_changed` sengaja broadcast global ke window hidup) |
| WIDGET-11 | Terimplementasi + test frontend | N/A + alasan (bukan 0) di widget/dashboard |

Fallback transparansi X11 tanpa compositor (AC-WIDGET-11) **belum diverifikasi manual**.

## Belum Terverifikasi / Gap yang Terbuka

1. **Screen time** (widget + Wellbeing) adalah Phase 3; WIDGET-01/AC-WIDGET-01 belum lengkap.
2. **Windows 10/11 dan macOS 12+**: belum ada build/launch/test; probe khusus OS (battery/thermal/GPU/fullscreen) belum diimplementasikan; hanya fallback `sysinfo` + `Unavailable`.
3. **X11 native**: foreground fullscreen EWMH, tray AppIndicator, posisi/always-on-top, resize native, transparansi tanpa compositor belum diuji manual.
4. **Wayland**: posisi absolut/always-on-top bergantung compositor; auto-hide melaporkan `Unsupported` dan tidak menyembunyikan widget.
5. **Tray/notifikasi interaktif**: pembuatan tray tidak gagal di log smoke, tetapi interaksi menu dan tampilan notifikasi tidak diuji manual; peringatan GTK non-fatal teramati.
6. **Opacity** hanya CSS alpha pada root widget, bukan transparansi window OS; keterbatasan ditampilkan di Settings.
7. **Pengukuran runtime**: belum ada benchmark DB 24 jam, hitungan transaksi/menit aktual, uji 20× perubahan setting, atau perekaman event ke window tersembunyi.
8. **Audit/CI**: `cargo audit`/`cargo deny` belum dijalankan; CI matrix 3 OS belum dieksekusi karena repo belum di-push.

## Rekomendasi

Lanjut ke **Phase 3 (Digital Wellbeing & Relax Mode)** untuk melengkapi screen time, idle/lock/suspend, break reminder, dan Relax Mode, sambil membawa gap verifikasi manual X11/Windows/macOS, native resize/tray, benchmark 24 jam, dan audit dependensi ke checklist Phase 6. Persetujuan pengguna diperlukan sebelum memulai Phase 3.

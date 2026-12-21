# 02 — Arsitektur Sistem blay.me

- **Status:** Disetujui; kontrak Phase 3 diperbarui sesuai implementasi terverifikasi lokal (Linux) per 2026-12-20
- **Versi:** 0.3 · **Tanggal:** 2026-12-20
- **Terkait:** `01-srs.md`, `docs/adr/*`, `04-repository-structure.md`, `06-cross-platform-implementation.md`

---

## 1. Prinsip Arsitektur

1. **Ports & Adapters (hexagonal ringan).** Domain dan engine tidak tahu OS. Semua akses OS/hardware lewat port di `blay-core`; implementasi nyata ada di `blay-platform`; SQLite adalah adapter untuk port persistensi.
2. **Satu arah data.** Rust adalah sumber kebenaran (source of truth) untuk telemetri, wellbeing, rekomendasi, dan tema. Frontend hanya merender state dan mengirim niat pengguna lewat command bertipe.
3. **Satu pemilik untuk tiap tugas latar.** Satu scheduler monitoring, satu engine wellbeing, satu DB writer. Tidak ada polling dari frontend; tidak ada penulisan DB dari banyak tempat.
4. **Latest-value coalescing.** Data real-time melewati `watch`/channel berkapasitas kecil sehingga consumer lambat tidak menumpuk antrean atau membocorkan memori.
5. **Honest capability model.** Setiap pembacaan sensor bertipe `SensorValue<T>` dengan alasan `Unavailable`; UI menampilkan N/A.
6. **Lazy & hidden-aware.** Window dashboard/relax dibuat saat dibutuhkan dan dihancurkan saat ditutup; event telemetri (`telemetry:update`) tidak dikirim ke window tersembunyi; sampling berubah ke mode latar saat tidak ada UI terlihat. Event preferensi (`settings:changed`, `theme:selection_changed`) memakai emit global agar window yang sedang tersembunyi tetap sinkron saat ditampilkan kembali.
7. **Local-only boundary.** Tidak ada HTTP client, socket keluar, atau plugin jaringan. CSP ketat; capability Tauri minimal (ADR-0009).
8. **Tidak ada aksi otomatis terhadap sistem.** Engine rekomendasi murni (pure) dan hanya menghasilkan teks/status.

---

## 2. Diagram Konteks (C4 Level 1)

```mermaid
flowchart LR
  User([Pengguna]) -->|berinteraksi| Blay["blay.me Desktop App<br/>(Linux · Windows · macOS)"]
  Blay -->|baca metrik, idle, lock/sleep| OS["OS / Hardware APIs<br/>procfs, sysfs, hwmon, power_supply,<br/>IOKit, Win32, D-Bus, X11"]
  Blay -->|baca/tulis lokal| DB[("SQLite lokal<br/>app data dir")]
  Blay -->|notifikasi native| OSNotify["Notification Center /<br/>Toast / D-Bus"]
  Blay -.->|TIDAK ADA| Cloud((Cloud / Telemetry))
  Blay -.->|TIDAK ADA| Remote((Remote Command))
```

**Batas kepercayaan:** satu-satunya egress yang diizinkan adalah notifikasi ke notification daemon OS (bukan jaringan oleh aplikasi; daemon OS yang menampilkannya). Tidak ada koneksi jaringan keluar.

---

## 3. Diagram Container (C4 Level 2)

```mermaid
flowchart TB
  subgraph Frontend["Frontend — React + TypeScript + Tailwind (WebView per window)"]
    W["Widget Window UI<br/>(compact bar)"]
    D["Dashboard Window UI<br/>(Overview · Wellbeing · Settings)"]
    R["Relax Window UI<br/>(fullscreen scenes + WebAudio)"]
    SH["Shared UI & Theme<br/>(tokens CSS vars, primitives, hooks)"]
    IPC["Typed IPC Client<br/>invoke + listen"]
    W --- SH
    D --- SH
    R --- SH
    W --> IPC
    D --> IPC
    R --> IPC
  end

  subgraph Shell["src-tauri — Tauri 2 App Shell (Composition Root)"]
    CMD["IPC Commands (validasi input)"]
    EVT["Event Publisher (coalesced, visibility-aware)"]
    WM["WindowManager + Tray + Autostart + Notifications"]
    STATE["AppState (wiring engine & konfigurasi)"]
    CAP["Capabilities & CSP"]
  end

  subgraph Engines["Engine Crates (domain, runtime-agnostic)"]
    MON["blay-monitoring<br/>scheduler · ring buffer · aggregator"]
    WELL["blay-wellbeing<br/>state machine · screen time · break/focus"]
    REC["blay-recommendations<br/>rules · scoring"]
  end

  subgraph Adapters["Adapter Crates"]
    PLAT["blay-platform<br/>LinuxProvider · WindowsProvider · MacOSProvider<br/>Idle / Session / Foreground monitors"]
    STORE["blay-storage<br/>SQLite writer actor · read conn · migrations · retention · backup"]
  end

  CORE["blay-core<br/>model · ports · errors · capabilities"]

  IPC <-->|"invoke (typed)"| CMD
  EVT -->|"events (typed)"| IPC
  CMD --> STATE
  STATE --> WM
  STATE --> MON
  STATE --> WELL
  STATE --> REC
  MON --> CORE
  WELL --> CORE
  REC --> CORE
  PLAT --> CORE
  STORE --> CORE
  MON -->|"snapshot tiap tick"| PLAT
  WELL -->|"idle / lock / sleep events"| PLAT
  MON -->|"agregat per menit"| STORE
  WELL -->|"sesi & daily stats"| STORE
  REC -->|"baca snapshot + ringkasan"| MON
  WM -->|"baca/tulis window state, settings"| STORE
```

---

## 4. Dependensi Crate (Cargo Workspace)

```mermaid
flowchart BT
  core["blay-core<br/>(model, ports, errors, capability types)"]
  platform["blay-platform<br/>(OS adapters)"]
  storage["blay-storage<br/>(SQLite adapter)"]
  monitoring["blay-monitoring<br/>(scheduler, ring buffer, aggregator)"]
  wellbeing["blay-wellbeing<br/>(screen time, breaks, focus)"]
  recs["blay-recommendations<br/>(pure rules + score)"]
  app["src-tauri<br/>(Tauri shell, IPC, windows, tray)"]

  core --> platform
  core --> storage
  core --> monitoring
  core --> wellbeing
  core --> recs
  platform --> app
  storage --> app
  monitoring --> app
  wellbeing --> app
  recs --> app
```

Aturan: panah menunjuk ke dependensi. `blay-monitoring`, `blay-wellbeing`, `blay-recommendations`, `blay-storage`, `blay-platform` **hanya** bergantung pada `blay-core` (dan library umum seperti `serde`, `thiserror`, `tracing`, `tokio`). Tidak ada crate domain yang memuat `#[cfg(target_os = ...)]` atau API OS langsung (kecuali `blay-platform`). `src-tauri` adalah satu-satunya tempat yang tahu Tauri.

---

## 5. Pipeline Telemetri

### 5.1 Alur utama

```mermaid
sequenceDiagram
  autonumber
  participant Sch as MonitoringScheduler (tokio)
  participant Prov as SystemProvider (blay-platform)
  participant RB as RingBuffer (in-memory)
  participant Evt as Event Publisher
  participant UI as Widget/Dashboard (jika terlihat)
  participant Agg as Aggregator
  participant DB as DbWriter (SQLite)

  loop tiap grup sesuai interval (CPU/RAM 2s, net 3s, temp 5s, battery 30s, disk 60s)
    Sch->>Prov: read group (spawn_blocking, non-overlap guard)
    Prov-->>Sch: GroupReading { SensorValue<T> ... }
    Sch->>RB: push sample (latest-value coalesce)
    Sch->>Evt: publish snapshot partial
    Evt->>UI: telemetry:update (hanya bila window terlihat)
  end
  loop tiap 60 detik (bucket menit)
    Sch->>Agg: finalize minute (samples dari RB)
    Agg->>DB: batched TX: system_snapshots(1 row/menit) + update daily_statistics
  end
  loop tiap 60 menit
    Agg->>DB: rollup hourly_statistics + prune sesuai retensi
  end
```

### 5.2 Grup polling & default

| Grup | Data | Default (foreground) | Minimum | Default (latar / tidak ada UI) |
|---|---|---|---|---|
| `cpu_ram` | CPU %, freq; RAM/swap | 2 dtk | 1 dtk | 30 dtk |
| `network` | rx/tx per detik, interface | 3 dtk | 1 dtk | dilewati |
| `thermal` | suhu, fan RPM | 5 dtk | 2 dtk | dilewati |
| `battery` | %, charging, health, power | 30 dtk | 10 dtk | 60 dtk |
| `storage` | usage volume, disk health | 60 dtk | 30 dtk | 300 dtk |
| `gpu` | usage, temp | 5 dtk | 2 dtk | dilewati |
| `processes` | top-N proses | 5 dtk (hanya saat dashboard terlihat) | 2 dtk | dilewati |
| `system` | uptime, hostname/OS | 60 dtk | 30 dtk | 300 dtk |

Semua nilai di atas adalah default yang dapat diubah dalam batas minimum. Mode latar dipilih otomatis saat tidak ada window terlihat (widget hidden/tray-only dan dashboard tertutup). Pengguna dapat memaksa interval sendiri; batas minimum tetap berlaku.

### 5.3 Aturan anti-leak & anti-duplikasi

- Scheduler adalah satu task supervisor yang memiliki `CancellationToken`; perubahan konfigurasi melakukan `cancel()` + `await` task lama (dengan timeout) sebelum membuat task baru.
- Setiap grup adalah task terpisah (atau `JoinSet`) sehingga satu pembacaan lambat (mis. WMI/IOKit) tidak memblokir grup lain. Guard `in_flight` per grup mencegah tumpang tindih; hasil yang terlambat dibuang bila sudah ada tick lebih baru.
- Panggilan provider yang blocking dijalankan di `spawn_blocking`; objek `sysinfo` di-refresh selektif (`RefreshKind`) dan tidak dishare antar grup.
- Ring buffer berukuran tetap (default 180 entri untuk 6 menit pada 2 dtk); tidak ada `Vec` tak terbatas.
- Event ke frontend dikirim lewat `watch` channel → task publisher melakukan `emit_to` hanya ke window yang terlihat (`is_visible()`); update real-time di-throttle ke ~2 dtk.
- Channel DB writer berkapasitas terbatas (mis. 256). Agregat menulis 1 baris per menit; event (break session, perubahan setting) ditulis segera. Jika antrean penuh, agregat non-kritis di-drop dan dihitung ulang dari bucket berikutnya (tidak pernah memblokir monitoring).

### 5.4 Agregasi & retensi

| Tabel | Isi | Granularitas | Retensi default |
|---|---|---|---|
| `system_snapshots` | 1 baris per menit: rata-rata metrik utama, nilai puncak di `extra_json` | 1 menit | 7 hari |
| `hourly_statistics` | rollup per jam (avg CPU/RAM, max temp, avg net, sampel) | 1 jam | 90 hari |
| `daily_statistics` | wellbeing + ringkasan metrik harian + skor kesehatan rata-rata | 1 hari (lokal) | 365 hari |
| `activity_sessions` | segmen active/idle/locked/asleep | per segmen | 365 hari |
| `break_sessions` | sesi istirahat | per sesi | 365 hari |
| `focus_sessions` | sesi fokus | per sesi | 365 hari |
| `notification_history` | kategori + aksi (tanpa isi sensitif) | per kejadian | 90 hari |

Retensi dijalankan oleh job berkala (default tiap 6 jam) dengan `DELETE ... WHERE ts < cutoff` per batch kecil + `PRAGMA incremental_vacuum` (atau `VACUUM` terkendali offline bila perlu). Setting retensi dibatasi rentang aman (mis. 1–3650 hari).

---

## 6. Digital Wellbeing State Machine

```mermaid
stateDiagram-v2
  [*] --> Initializing
  Initializing --> Active : unlocked + awake + tracking ON
  Initializing --> Locked : session terkunci
  Initializing --> Paused : tracking OFF

  Active --> Idle : idle_sec >= threshold
  Idle --> Active : idle OS < threshold (input kembali)
  Active --> Locked : lock event
  Active --> Asleep : suspend/sleep event
  Idle --> Locked : lock event
  Idle --> Asleep : suspend/sleep event
  Locked --> Active : unlock + awake + idle < threshold
  Locked --> Idle : unlock + idle >= threshold
  Asleep --> Active : resume + unlocked + idle < threshold
  Asleep --> Idle : resume + idle >= threshold
  Asleep --> Locked : resume + terkunci

  Active --> Paused : tracking OFF
  Idle --> Paused : tracking OFF
  Locked --> Paused : tracking OFF
  Asleep --> Paused : tracking OFF
  Paused --> Initializing : tracking ON

  note right of Active
    active_seconds bertambah memakai monotonic clock.
    Tick default 5 dtk; segmen ditutup saat state berubah
    dan di-flush minimal tiap 60 dtk.
  end note
  note right of Asleep
    Gap > 2x tick + margin dianggap tidak aktif
    (sleep/clock jump), tidak dikreditkan sebagai active.
  end note
```

**Sumber kebenaran waktu:** `tokio::time::Instant` (monotonic) untuk durasi; `SystemTime`/wall clock hanya untuk timestamp & bucket hari lokal. Jika terjadi lompatan wall clock (NTP/DST/timezone change), durasi tidak terpengaruh; bucket harian ditentukan saat flush.

**Idle API per OS** (detail di `06`): Linux X11 (XScreenSaver), Linux Wayland (GNOME Mutter IdleMonitor D-Bus; lainnya Unavailable), Windows `GetLastInputInfo`, macOS `CGEventSourceSecondsSinceLastEventType`. Bila idle API tidak tersedia, engine masuk mode **Degraded**: hanya lock/awake yang diandalkan, UI memberi label "Idle detection unavailable" dan pengguna dapat memilih tracking dimatikan. Tidak ada fallback ke perekaman input.

**Break reminder:** dihitung dari akumulasi `active_seconds` sejak reset terakhir (break selesai / snooze habis / dismiss). Saat ambang tercapai → `notification_history(shown)` → notifikasi native + toast. Snooze menambah `snooze_until = now + snooze_duration` dan menunda jadwal. Sesi break/focus dan statusnya disimpan di tabel masing-masing.

---

## 7. Model Window & Widget

### 7.1 Window

| Window | Label | Dibuat | Dekorasi | Sifat |
|---|---|---|---|---|
| Dashboard | `main` | Lazily saat pertama dibuka; dihancurkan saat ditutup (`destroy`) | Native | Resizable; ukuran/posisi dipersist; dapat dibuka dengan `/?window=main&view=settings` |
| Widget | `widget` | Dibuat saat startup/transisi hanya bila himpunan `hidden_reasons` kosong | Frameless, transparan | Tinggi tetap 92 px logis; lebar 320–640 px logis; always-on-top default ON; skip taskbar; tidak mencuri fokus saat update |
| Relax | `relax` | Lazily saat Relax dimulai; dihancurkan saat exit | Native (fullscreen, tanpa dekorasi) | 5 scene SVG prosedural, 4 soundscape WebAudio opt-in, timer berbasis timestamp, terhubung ke `break_sessions` |
| Tray | — | Selalu | — | Ikon + menu |

Menu tray Phase 3: Show Dashboard · Show Widget · Relax · screen time hari ini (label dinamis) · Pause/Resume tracking (check item) · Display Mode (Floating/Tray-Only/Auto-Hide, check item tersinkron) · Settings… · Quit blay.me. Tidak ada "Quit" yang tersembunyi di tombol close dashboard. Tray tidak tersedia di sebagian sesi (mis. GNOME tanpa ekstensi AppIndicator); aksi Quit/mode juga tersedia di Settings atau widget, dan keterbatasan dilaporkan di UI/log.

### 7.2 Display mode

```mermaid
stateDiagram-v2
  [*] --> Floating
  Floating --> TrayOnly : pilih Tray-only
  Floating --> AutoHide : pilih Auto-hide
  AutoHide --> Floating : pilih Floating
  AutoHide --> TrayOnly : pilih Tray-only
  TrayOnly --> Floating : pilih Floating
  TrayOnly --> AutoHide : pilih Auto-hide

  state Floating {
    [*] --> WidgetVisible
    WidgetVisible --> WidgetPill : sembunyikan (ciut ke pill)
    WidgetPill --> WidgetVisible : klik pill atau show dari tray
  }
  state AutoHide {
    [*] --> AutoShown
    AutoShown --> AutoHidden : foreground fullscreen terdeteksi
    AutoHidden --> AutoShown : fullscreen berakhir
  }
```

Aturan visibilitas widget dinyatakan sebagai himpunan alasan penyembunyian (`hidden_reasons`): `tray_only`, `manual`, `fullscreen`, `dashboard_or_relax_open`. Widget tampil **jika dan hanya jika** himpunan kosong. Bukti/state window efektif untuk frontend dikirim lewat event `window:state` (hanya ke window terlihat).

### 7.3 Perilaku penting

- **Tidak merebut fokus:** update telemetri hanya mengubah state React. Tidak ada `set_focus`, `show` paksa, atau `set_always_on_top` berulang. Peringatan platform: pada Windows, non-activating hint (`WS_EX_NOACTIVATE`) dipertimbangkan hanya bila klik widget tetap berfungsi; jika tidak, widget tetap menerima klik biasa (fokus saat diklik adalah perilaku normal) — tetapi refresh tidak pernah memfokuskan.
- **Drag:** handle header/badan widget memanggil native window drag lewat command Rust `window_command { action: "start_dragging" }`. Gerakan pointer badan > 4 px memicu drag dan menekan klik dari gesture yang sama. Posisi difinalkan lewat event `Moved`/`Resized`/`ScaleFactorChanged` dengan debounce 500 ms, lalu disimpan ke `window_state`.
- **Resize:** tiga jalur yang semuanya berujung pada lebar logis 320–640 px dan tinggi tetap 92 px: (a) handle tepi kanan native memanggil `window_command { action: "start_resize_right" }` (`start_resize_dragging(East)` via `tauri-runtime`), dengan size hint Tauri + clamp/`set_size` di maintenance tick; (b) slider lebar; (c) preset Compact 370 / Standard 475 / Wide 560 lewat `widget_set_geometry { width }`. Ukuran disimpan di `window_state`; event `window:state` memperbarui UI. Dukungan resize native bergantung WM/compositor (best-effort; fallback slider/preset selalu ada).
- **Opacity:** nilai 0.60–1.00 disimpan di `settings.widget_opacity` dan dikirim lewat `WidgetGeometryDto`. Tauri 2.13 tidak menyediakan `set_opacity` window native untuk WebView; karena itu opacity diterapkan sebagai CSS `opacity` pada root widget (60–100%), bukan transparansi window OS. Keterbatasan ini dicatat di Settings dan laporan Phase 2.
- **Klik vs drag:** frontend melacak perpindahan pointer > 4 px untuk membedakan klik (expand) dari drag; klik yang terkirim dari gesture drag ditekan ~300 ms tanpa memblokir klik berikutnya. Tombol Expand/Relax/Hide/Widget options dan handle resize menghentikan propagasi.
- **Multi-monitor & DPI:** posisi/ukuran window disimpan dalam koordinat physical + `scale_factor`; validasi saat restore memakai daftar monitor aktif dari Tauri (`available_monitors`). Layout monitor diperiksa ulang berkala (3 dtk) oleh maintenance tick; bila berubah, window yang terbuka di-clamp/dipindahkan ke monitor yang tersedia dan state tersimpan diperbarui. Jika monitor asal hilang, pilih monitor utama dan clamp ke area kerja.
- **Wayland:** compositor tidak mengizinkan client menentukan posisi window; window tetap bisa di-drag oleh pengguna tetapi posisi absolut tidak dapat di-restore dan always-on-top dapat diabaikan compositor. Aplikasi menampilkan catatan di Settings dan tidak berpura-pura berhasil. Lihat `06` dan risk R-01.
- **Transparency fallback:** widget memakai `transparent(true)` + dekorasi nonaktif; token permukaan memberi latar solid/translucent sesuai tema. Pada X11 tanpa compositor, transparansi OS dapat tampil solid/gelap; fallback visual penuh belum diotomasi dan harus diverifikasi manual (lihat laporan Phase 2).
- **Auto-hide:** aktif hanya jika mode Auto-hide dipilih; `ForegroundMonitor` di-poll tiap 500 ms hanya selama mode itu. Di Wayland detektor mengembalikan `Unavailable(NotSupportedInSession)`; UI menandai "Auto-hide unavailable on this session" dan mode efektif tidak menyembunyikan widget karena fullscreen. Kegagalan/izin detector tidak pernah menyembunyikan widget secara diam-diam.

### 7.4 Relax Mode (Phase 3)

- **Window:** dibuat lazy oleh `WindowManager` dengan `.fullscreen(true)`, tanpa dekorasi, judul "blay.me — Relax"; ditutup lewat command `close_relax` (tombol Exit atau tombol `Esc` di frontend). Penutupan mendadak/visibility invisible ≥ 2 dtk juga menyelesaikan sesi break sebagai `exited` lewat tick runtime.
- **Scene:** 5 scene SVG prosedural di `src/features/relax/RelaxScenes.tsx` (Forest, Mountain, Ocean, Rain, Lake) memakai token warna CSS dan animasi CSS (`relax-motion`, `relax-wave`, dll.) yang dimatikan saat `data-relax-paused="true"` atau `prefers-reduced-motion`.
- **Audio opt-in:** `AmbientAudioEngine` (`src/features/relax/audio.ts`) membuat `AudioContext` secara lazy hanya saat tombol Play diklik; 4 soundscape (Lo-fi Chord Drone, Forest Rain, Ocean Waves, Lake Breeze) dibangun dari oscillator/filter/noise buffer; `pause()` men-suspend context, `dispose()` menutup context dan memutus node. Volume 0–1 dipersist lewat `relax_set_volume` (0–100% di UI).
- **Timer & sesi:** `relax_start` idempoten mengembalikan sesi aktif atau membuat baris `break_sessions` (`planned_seconds` 60–3600, `source` manual/reminder) dan membuka window; `RelaxApp` menghitung sisa waktu dari `startedAt`/`plannedSeconds` dengan interval 250 ms, mengabaikan gap > 3 dtk (suspend/clock jump), dan pause saat state engine `asleep` atau dokumen tersembunyi. `relax_finish` (`timer_finished` / `exited`) menutup sesi: timer selesai atau actual ≥ 90% planned → `completed`, actual 0 → `skipped`, selain itu `interrupted`.
- **Emit:** perubahan state/sesi dipublikasikan `wellbeing:update` ke `main` dan `relax` yang terlihat; pengingat istirahat native/`app:toast` hanya dikirim ke `main` yang terlihat dan dicatat di `notification_history` saat benar-benar dikirim.

---

## 8. Theme System Architecture

```mermaid
flowchart LR
  CSS["tokens.css<br/>[data-color][data-surface] → CSS variables"] --> Root["html[data-color][data-surface]"]
  Meta["theme metadata TS<br/>(presets, labels, preview swatch refs)"] --> Provider["ThemeProvider<br/>(reads bootstrap + listens theme:selection_changed)"]
  Provider --> Root
  Root --> UI["Komponen UI<br/>hanya var(--token) / class Tailwind bertoken"]
  DB[("themes + settings")] --> Rust["Rust: set_theme_selection / bootstrap"]
  Rust -->|event + response| Provider
  Provider -->|invoke set_theme_selection| Rust
```

- **Token tunggal:** file CSS mendefinisikan seluruh token untuk 3 color theme × 3 surface style (9 blok). Tidak ada nilai warna di komponen atau di file TS komponen; test memindai `src/` terhadap literal warna (`#hex`, `rgb(`, `hsl(`) dan gagal bila menemukannya di luar folder token.
- **Preset:** Dark Glass = `dark:glass`, Light Glass = `light:glass`, Neon Accent = `neon:glass`. Surface style kustomisasi (bila D-01 disetujui): Glass/Flat/Clay.
- **Tanpa flash:** window dibuat tersembunyi (`visible(false)`) dan baru ditampilkan setelah siap; skrip pra-paint `public/theme-bootstrap.js` membaca cache `localStorage` (`blay.theme.v1`, `blay.followSystem.v1`) untuk memasang `data-color`/`data-surface` sebelum paint pertama. SQLite tetap sumber kebenaran; `bootstrap` mengembalikan tema aktif + flag System, dan `ThemeProvider` memperbarui atribut di `useLayoutEffect` sebelum paint React. Bila cache hilang/rusak, skrip mengabaikannya dan tema SQLite diterapkan saat bootstrap (satu-satunya kondisi tanpa jaminan pra-paint).
- **Live switch:** `set_theme_selection { themeId, followSystem }` memvalidasi id terhadap `themes`, menyimpan pilihan ke `settings` (termasuk `theme_follows_system`), dan mengirim event `theme:selection_changed` lewat `app.emit` global ke window yang ada (termasuk window tersembunyi agar tema tetap sinkron saat ditampilkan kembali). `set_theme { themeId }` adalah command manual yang tersisa untuk kompatibilitas dan memaksa `followSystem=false`. Tidak perlu restart.
- **System mode:** frontend memantau `matchMedia('(prefers-color-scheme: dark)')` secara live; saat `followSystem=true`, tema efektif adalah `dark:glass` atau `light:glass` dan perubahan OS langsung diterapkan. Mematikan System mode menyimpan tema yang sedang tampil sebagai pilihan manual (tidak kembali ke pilihan lama yang basi).
- Detail token & kontras: ADR-0007.

---

## 9. Data Model (ER Diagram)

```mermaid
erDiagram
  SETTINGS {
    TEXT key PK
    TEXT value "JSON scalar"
    INTEGER updated_at
  }
  THEMES {
    TEXT id PK "mis. dark:glass"
    TEXT name
    TEXT color_theme "dark|light|neon"
    TEXT surface_style "glass|flat|clay"
    INTEGER is_builtin
    TEXT tokens_json "nullable, future custom"
    INTEGER created_at
    INTEGER updated_at
  }
  SYSTEM_SNAPSHOTS {
    INTEGER id PK
    INTEGER ts UK "unix sec, bucket 1 menit"
    REAL cpu_pct
    REAL cpu_freq_mhz
    INTEGER ram_used_bytes
    INTEGER ram_total_bytes
    INTEGER swap_used_bytes
    INTEGER swap_total_bytes
    REAL gpu_pct
    REAL gpu_temp_c
    REAL temp_c
    INTEGER fan_rpm
    INTEGER disk_used_bytes
    INTEGER disk_total_bytes
    REAL battery_pct
    INTEGER battery_charging
    REAL battery_health_pct
    REAL battery_power_w
    INTEGER net_rx_bps
    INTEGER net_tx_bps
    INTEGER uptime_s
    INTEGER health_score
    INTEGER health_coverage_pct
    TEXT extra_json "peak/min, sensor reasons"
    INTEGER created_at
  }
  HOURLY_STATISTICS {
    INTEGER ts_hour PK
    REAL avg_cpu_pct
    REAL avg_ram_used_bytes
    REAL max_temp_c
    REAL avg_battery_pct
    REAL avg_net_rx_bps
    REAL avg_net_tx_bps
    INTEGER sample_count
    INTEGER created_at
  }
  DAILY_STATISTICS {
    TEXT day_key PK "YYYY-MM-DD lokal"
    INTEGER active_seconds
    INTEGER idle_seconds
    INTEGER locked_seconds
    INTEGER focus_seconds
    INTEGER break_seconds
    INTEGER breaks_completed
    REAL avg_cpu_pct
    REAL avg_ram_pct
    REAL max_temp_c
    REAL min_battery_pct
    INTEGER health_score_avg
    INTEGER health_coverage_pct
    INTEGER updated_at
  }
  ACTIVITY_SESSIONS {
    INTEGER id PK
    TEXT day_key
    TEXT state "active|idle|locked|asleep"
    INTEGER started_at
    INTEGER ended_at
    INTEGER duration_s
    INTEGER created_at
  }
  BREAK_SESSIONS {
    INTEGER id PK
    INTEGER started_at
    INTEGER ended_at
    INTEGER planned_seconds
    INTEGER actual_seconds
    TEXT status "in_progress|completed|skipped|snoozed|interrupted"
    TEXT source "reminder|manual"
    INTEGER created_at
  }
  FOCUS_SESSIONS {
    INTEGER id PK
    INTEGER started_at
    INTEGER ended_at
    INTEGER active_seconds
    TEXT status "in_progress|completed|cancelled|interrupted"
    INTEGER created_at
  }
  NOTIFICATION_HISTORY {
    INTEGER id PK
    INTEGER ts
    TEXT kind "break|thermal|storage|battery|system"
    TEXT severity "info|warning|critical"
    TEXT action "shown|snoozed|opened_relax|dismissed"
    INTEGER snooze_until
    INTEGER created_at
  }
  SCHEMA_MIGRATIONS {
    INTEGER version PK
    INTEGER applied_at
    TEXT description
  }

  SETTINGS }o--o| THEMES : "theme.active_id"
```

**Kolom nullable = sensor tidak tersedia** (jangan diisi 0 sebagai pengganti). Index: `system_snapshots(ts)` unik, `activity_sessions(day_key, started_at)`, `break_sessions(started_at)`, `focus_sessions(started_at)`, `notification_history(ts)`, `hourly_statistics(ts_hour)`. Foreign key hanya untuk relasi yang benar-benar dimiliki; key-value settings tidak memakai FK agar urutan migrasi sederhana.

**Kebijakan penulisan (single writer):** `DbWriter` adalah satu OS thread pemilik `rusqlite::Connection` (WAL, `synchronous=NORMAL`, `busy_timeout=5s`, `foreign_keys=ON`). Perintah datang lewat channel berkapasitas terbatas. Query baca berat (grafik historis) memakai koneksi read-only terpisah (mode `SQLITE_OPEN_READ_ONLY`) pada `spawn_blocking` dengan semaphore; WAL memungkinkan pembacaan bersamaan tanpa mengunci writer. Backup dijalankan lewat mekanisme backup SQLite ke file sementara lalu di-rename atomik.

---

## 10. Kontrak IPC & Event

### 10.1 Prinsip
- Hanya command Rust bertipe; tidak ada akses langsung frontend ke API window/filesystem/shell/network.
- Setiap command menerima `WebviewWindow` dan memeriksa label pemanggil yang diizinkan (widget/main/relax) sebelum mengeksekusi.
- Input: struct dengan `#[serde(deny_unknown_fields)]`, enum tertutup, batas numerik/panjang string. Input tidak valid → error terstruktur, tidak ada panic.
- Output: error `AppError { code, message }` dengan kode stabil (`Validation`, `Unavailable`, `NotFound`, `Storage`, `Permission`, `Internal`).

### 10.2 Daftar command (kontrak Phase 2–4 yang diimplementasikan)

Semua input memakai `#[serde(rename_all = "camelCase", deny_unknown_fields)]`; DTO output camelCase. Command Phase 4 (health, history, backup) diimplementasikan dan hanya dapat dipanggil `main`.

| Command | Pemanggil (allowlist label) | Input | Output |
|---|---|---|---|
| `bootstrap` | main, widget, relax | — | appVersion, tema aktif + `themeFollowsSystem`, settings, widgetGeometry, capabilities, `initialTelemetry`, `initialWellbeing`, monitors, environmentNotes, windowPositioningSupported |
| `get_telemetry` | main, widget | — | `{ snapshot, series }` terbaru (snapshot grup belum tersampel = `null`) |
| `get_settings` | main | — | `SettingsDto` dari cache tervalidasi |
| `update_setting` | main | `{ key: SettingKey (wire key tertutup), value }` | `SettingsDto` setelah tervalidasi & tersimpan |
| `set_theme_selection` | main | `{ themeId, followSystem }` | `ThemeSelectionDto`; emit `theme:selection_changed` |
| `set_theme` | main | `{ themeId }` | `ThemeDto`; paksa manual (`followSystem=false`) |
| `get_theme_follows_system` | main | — | boolean dari SQLite |
| `window_command` | per aksi (lihat di bawah) | `{ action: WindowActionInput }` | — |
| `widget_set_geometry` | widget, main | `{ width?, opacity?, alwaysOnTop? }` minimal satu field; width 320–640 logis, opacity 0.60–1.00 | `WidgetGeometryDto` efektif |
| `test_notification` | main | `{ title, body }` (1–120 / 1–500 karakter) | —; hanya bila notifications ON & izin Granted |
| `get_wellbeing_state` | main | — | `WellbeingStateDto`: state, screen time/break/focus hari ini, timeline per jam, 7 hari terakhir, sesi, jadwal break, riwayat notifikasi |
| `wellbeing_start_break` | main | — | `BreakStartedDto { sessionId, startedAt, plannedSeconds, source }`; idempoten bila sesi Relax aktif; membuka window Relax |
| `wellbeing_snooze` | main | — | `WellbeingStateDto`; menunda pengingat selama `snooze_secs` dan mencatat aksi `snoozed` |
| `wellbeing_dismiss` | main | — | `WellbeingStateDto`; mereset akumulasi aktif dan mencatat aksi `dismissed` |
| `wellbeing_delete_history` | main | — | `WellbeingStateDto`; menghapus activity/break/focus/notification history |
| `focus_start` | main | — | `WellbeingStateDto`; idempoten selama sesi fokus aktif |
| `focus_stop` | main | — | `WellbeingStateDto`; menyimpan durasi aktif saja |
| `relax_session_start` | relax | `{ source?: "manual" \| "reminder", plannedSeconds }` (60–3600) | `WellbeingStateDto`; membuat atau mengembalikan sesi `break_sessions` aktif |
| `relax_session_finish` | relax | `{ reason: "timer_finished" \| "exited" }` | `WellbeingStateDto`; status `completed`/`interrupted`/`skipped` sesuai aturan aktual vs planned |
| `relax_set_volume` | relax, main | `{ volume: 0.0–1.0 }` | `SettingsDto`; divalidasi lewat pipeline setting yang sama (`SettingKey::RelaxVolume`) |
| `get_health_evaluation` | main | — | `HealthEvaluationDto { evaluation, evaluatedAt }` dari snapshot + series terbaru dan break schedule; tanpa skor palsu bila sensor tidak tersedia |
| `delete_metrics_history` | main | — | `HistoryDeletionDto`; menghapus `system_snapshots`, `hourly_statistics`, `daily_statistics` (wellbeing/settings/tema dipertahankan) |
| `delete_notification_history` | main | — | `HistoryDeletionDto`; menghapus `notification_history` saja |
| `delete_all_history` | main | — | `HistoryDeletionDto`; menghapus metrics, daily statistics, activity/break/focus sessions, notifications (settings/tema dipertahankan) |
| `create_backup` | main | — | `BackupInfoDto { fileName, createdAt, sizeBytes }`; backup SQLite konsisten di `app_data_dir/backups`, menyimpan 7 backup terbaru |
| `list_backups` | main | — | `BackupInfoDto[]` terurut terbaru |
| `restore_backup` | main | `{ fileName }` (hanya pola `blay-backup-<digit>.db`) | `RestoreBackupDto { settings, theme }`; lewat single writer, reload settings/tema/polling/tray lalu emit `settings:changed` + `theme:selection_changed` |

Aksi `window_command` (closed enum snake_case): `start_dragging` (widget), `start_resize_right` (widget), `open_dashboard`, `close_dashboard`, `hide_widget`, `show_widget`, `open_relax`, `close_relax`, `minimize`, `minimize_to_widget`, `toggle_always_on_top`. Allowlist per label: `main` boleh semua kecuali drag/resize; `widget` boleh drag/resize, open/hide/show, open/close relax, minimize/minimize_to_widget, toggle_always_on_top; `relax` hanya open_dashboard, close_dashboard, close_relax. Aksi di luar allowlist ditolak `AppError::permission` sebelum menyentuh window.

Catatan tray: menu Settings membuka dashboard lewat `open_dashboard_at(true, Some("settings"))` — bila `main` belum ada, URL dibuat `/?window=main&view=settings`; bila sudah ada, event `navigate` dikirim ke `main`. Perintah menu tray memakai pipeline `settings_service::apply_setting_update` yang sama dengan command IPC; kegagalan mengubah mode mengembalikan check item ke setting tersimpan.

### 10.3 Event (kontrak Phase 2–4 yang diimplementasikan)

| Event | Penerima | Frekuensi | Payload |
|---|---|---|---|
| `telemetry:update` | `main` dan/atau `widget` yang terlihat | throttle 2 dtk; segera setelah window terlihat kembali | `{ snapshot, series }` |
| `settings:changed` | semua window yang ada (emit global; termasuk window tersembunyi yang masih hidup) | saat setting berhasil disimpan | `SettingsDto` |
| `window:state` | window terlihat | saat visibilitas/geometri/mode berubah | `{ displayMode, widget, widgetHiddenReasons, widgetVisible, mainVisible, relaxVisible }` |
| `theme:selection_changed` | semua window yang ada (emit global; termasuk window tersembunyi yang masih hidup) | saat tema/System mode diubah | `{ themeId, name, colorTheme, surfaceStyle, followsSystem }` |
| `navigate` | `main` | saat tray membuka Settings pada dashboard yang sudah ada | string `"settings"` (nilai valid: `overview`, `settings`, `wellbeing`) |
| `wellbeing:update` | `main` dan `relax` yang terlihat | tiap tick 5 dtk bila DTO berubah, dan setelah aksi wellbeing/relax/focus | `WellbeingStateDto` |
| `app:toast` | `main` yang terlihat | saat pengingat istirahat dikirim (notifikasi native + toast) | `ToastDto { id, kind, title, body, createdAt }` |
| `health:update` | `main` yang terlihat | tiap tick 5 dtk task health | `HealthEvaluationDto { evaluation, evaluatedAt }` |

`telemetry:update` hanya di-emit ke window yang terlihat (`main`/`widget`); saat tidak ada window terlihat, publisher menahan `dirty` dan mengirim snapshot terbaru begitu `main`/`widget` kembali terlihat (tanpa burst catch-up). `window:state` hanya ke window terlihat. `settings:changed` dan `theme:selection_changed` adalah pengecualian yang disengaja: keduanya broadcast global ke window hidup (termasuk yang tersembunyi) supaya state preferensi tidak basi saat window ditampilkan kembali; keduanya tidak memicu polling/timer baru. `wellbeing:update` dan `app:toast` hanya dikirim ke window terlihat; engine tetap berjalan saat semua UI tersembunyi (dengan interval monitoring latar) dan state terbaru tersedia lewat `get_wellbeing_state`/`bootstrap`. Event Phase 4 yang diimplementasikan adalah `health:update` (hanya ke `main` yang terlihat; task health tetap mengevaluasi dan menyimpan skor tiap ≤60 dtk lewat single writer meski UI tersembunyi). Event `recommendations:update`/`capabilities:update` yang sempat direncanakan tidak dibuat; frontend memuat evaluasi lewat `get_health_evaluation` dan berlangganan `health:update`. Tidak ada payload HTML.

---

## 11. Model Konkurensi & Lifecycle

```mermaid
flowchart LR
  subgraph Tokio["Tokio runtime (dikelola Tauri)"]
    TS["Scheduler supervisor<br/>(cpu_ram, network, thermal, ...)"]
    WEL["Wellbeing task (tick 1–5 dtk)"]
    REC["Health task (tick 5 dtk, persist ≤60 dtk)"]
    PUB["Event publisher (watch coalesce)"]
    RET["Retention/rollup task (per jam)"]
    UIH["IPC handlers (request/response)"]
  end
  subgraph Blocking["Blocking pool / dedicated thread"]
    PROV["Provider calls<br/>(spawn_blocking, per grup)"]
    DBW["DbWriter thread<br/>(1 koneksi tulis)"]
    DBR["Read queries<br/>(read-only conn + semaphore)"]
  end
  TS --> PROV
  WEL --> PROV
  TS --> PUB
  WEL --> PUB
  REC --> PUB
  UIH --> DBW
  UIH --> DBR
  TS --> DBW
  WEL --> DBW
  RET --> DBW
```

- **Startup (Phase 3):** plugin single-instance/autostart/notification → inisialisasi log lokal → buka DB + migrasi + `quick_check` lewat `DbWriter` → load settings → buat `WindowManager` + mulai engine monitoring (provider nyata + sink DB + buffer) → buat `WellbeingRuntime` (rekonsiliasi sesi break/focus tak selesai dari crash, probe capability wellbeing, tick pertama sinkron) dan daftarkan state/lifecycle → buat tray + `TrayMenuState` (label screen time + check tracking) → spawn task wellbeing 5 dtk, retensi (langsung saat startup lalu tiap 6 jam), bridge visibilitas, dan publisher telemetri → `WindowManager::initialize` (reconcile widget sesuai `hidden_reasons`, start background tick 250 ms) → buka dashboard saat startup pada peluncuran manual (window `main` dibuat + difokuskan; widget otomatis tersembunyi lewat reason `dashboard_or_relax_open`). Peluncuran lewat login/autostart (`--autostart`) tidak membuka dashboard dan tetap di mode tray/widget. Frontend memanggil `bootstrap` saat window siap.
- **Shutdown (menu Quit):** `request_quit` menandai quit + `app.exit(0)` → `RunEvent::Exit` mem-flush geometri tertunda → `Lifecycle::shutdown` memanggil `WellbeingRuntime::shutdown()` (flush segmen aktif, akhiri sesi break/focus in-progress, rekonsiliasi sisa baris) lalu menghentikan monitor (flush agregat terakhir, timeout 2 dtk) dan menutup `DbWriter` (termasuk checkpoint). Menutup dashboard/widget biasa tidak memicu exit aplikasi karena `RunEvent::ExitRequested` tanpa kode eksplisit dicegah.
- **Maintenance tick (250 ms):** cek monitor layout tiap 3 dtk, flush geometri yang debounce-nya jatuh tempo (dengan clamp ukuran widget), deteksi minimize window utama/relax, dan (hanya mode Auto-hide) poll fullscreen tiap 500 ms. Tidak ada task monitoring baru yang dibuat saat setting berubah; `update_polling` hanya mengganti rencana scheduler.
- **Retensi:** berjalan saat startup dan tiap 6 jam lewat `DbClient::call(run_retention)`, menghapus baris lewat batas jendela snapshot/hourly/daily/notifications/activity sessions lalu incremental vacuum.
- **Health task (Phase 4):** tick 5 dtk mengevaluasi `blay-recommendations` dari snapshot/series terbaru + break schedule; emit `health:update` ke `main` hanya saat terlihat, persist skor/coverage ke snapshot terbaru dan rata-rata harian maksimal sekali per 60 dtk, serta mengirim notifikasi Critical dengan cooldown 15 menit **per rule** (tracker per rule di memori; fallback riwayat DB per notification kind hanya saat cold start untuk rule yang belum pernah terkirim di sesi; riwayat mencatat kind, severity, action tanpa isi pesan).
- **Suspend/Resume:** session monitor mengirim event; wellbeing menutup segmen aktif sebelum suspend; pada resume, gap waktu tidak dikreditkan; monitoring melewati tick yang terlewat (tidak mengejar).
- **Crash:** segmen aktif yang belum ditutup direkonsiliasi saat startup (tidak ada segmen "open" yang ditulis sebelum ditutup; crash kehilangan maksimal 60 dtk aktivitas terakhir — trade-off write budget yang disepakati).
- **Error DB:** error ditangani di writer; UI menerima status `storage_degraded`; aplikasi tidak panic. Bila DB tidak bisa dibuka, aplikasi menampilkan dialog error dan tetap bisa dibuka dalam mode terbatas atau keluar dengan pesan jelas (keputusan di Phase 1 test).
- **No unwrap di jalur runtime** untuk operasi IO/sensor; `unwrap` hanya di test/konstanta yang terbukti.

---

## 12. Error Model & Capability

```rust
// Ilustrasi kontrak (bukan implementasi final)
pub enum SensorValue<T> {
    Available(T),
    Unavailable { reason: UnavailabilityReason, detail: Option<String> },
}
pub enum UnavailabilityReason {
    NotImplementedOnOs, NoHardware, PermissionDenied,
    NotSupportedInSession, ReadFailed, Timeout, DisabledByUser,
}
```

`Capability { id, status: Available | Unavailable(reason), detail }` dilaporkan per fitur: cpu, cpu_freq, gpu, temp, fan, disk_health, battery, battery_health, power_draw, net, processes, idle_detection, lock_events, suspend_events, foreground_fullscreen, notifications, autostart, tray, transparency. UI Settings menampilkan tabel "System capabilities" agar pengguna tahu apa yang didukung perangkatnya.

---

## 13. Keamanan Arsitektur (ringkas; detail ADR-0009)

- **Proses tunggal** dengan hak user biasa; tidak ada helper privileged.
- **Tidak ada plugin jaringan/fs/shell/process** di `Cargo.toml` maupun capabilities frontend.
- **Capabilities per window:** hanya event listen/unlisten (+ `core:window:allow-start-dragging` bila drag native dari JS diperlukan). Semua operasi window lain lewat command Rust dengan validasi label pemanggil.
- **CSP:** `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self' ipc: http://ipc.localhost; media-src 'none'; object-src 'none'; frame-src 'none'; base-uri 'self'; form-action 'none'`. Tidak ada aset eksternal/font CDN.
- **Tidak ada `dangerouslySetInnerHTML`, `eval`, atau pemuatan skrip eksternal.**
- **Log lokal** di `logs/` dengan rotasi harian dan retensi 7 hari; level INFO; tidak log isi payload sensor detail bila tidak perlu.
- **Privasi data:** tidak ada field sensitif di skema; `processes` hanya di memori, tidak dipersist; nama proses diperlakukan sebagai teks tak tepercaya.
- **Backup** dibatasi di dalam direktori app data; tidak menerima path arbitrer dari frontend.

---

## 14. Frontend Architecture (ringkas)

- React 19 + TypeScript strict + Vite + Tailwind CSS v4 (token CSS variables) + Lucide. Chart wellbeing (timeline per jam, statistik mingguan) adalah SVG kustom bertoken; Recharts tidak menjadi dependensi.
- Root `App.tsx` menentukan window dari query `?window=main|widget|relax` (default `main`): `WidgetApp`, `DashboardApp`, `RelaxApp`; `bootstrap` adalah satu-satunya sumber data awal.
- Lapisan: `lib/ipc` (`commands.ts`, `events.ts`, `types.ts` — satu-satunya tempat memanggil `invoke`/`listen`) → `hooks` (`useBootstrap`, `useTelemetry`, `useSettings`, `useWindowManager`, `useWellbeing`) → `features/*` (`dashboard/OverviewPanel`, `ProcessCard`, `SettingsPanel`, `settings/ThemePicker`, `telemetry/reading`, `wellbeing/WellbeingPanel`, `wellbeing/ToastHost`, `relax/RelaxApp`, `relax/RelaxScenes`, `relax/audio`) → `components/ui` (`Sparkline`, `BlayMark`, `NumberSettingRow`). Settings memakai ulang `NumberSettingRow` untuk field numerik wellbeing.
- Tidak ada `fetch`/XHR/WebSocket dan tidak ada polling sensor dari frontend. `useTelemetry` mengambil snapshot sekali saat mount lalu hanya mendengarkan `telemetry:update`.
- Window tersembunyi tidak menerima event (filter di Rust), sehingga tidak ada pembaruan state/timer telemetri saat hidden. Belum ada hook `useWindowVisible` khusus; animasi CSS di window tersembunyi berhenti karena window di-hide, dan `prefers-reduced-motion` ditangani di CSS.
- Tema: cache `localStorage` hanya petunjuk pra-paint (`blay.theme.v1`, `blay.followSystem.v1`); semua setting lain hanya di memori/SQLite. Form Settings memakai komponen terkontrol/ref untuk menghindari submit ganda.

---

## 15. Pemetaan Dokumen & Implementasi

| Topik | Dokumen |
|---|---|
| Requirement & prioritas | `01-srs.md` |
| Keputusan arsitektur | `docs/adr/ADR-0001` … `ADR-0012` |
| Struktur file & modul | `04-repository-structure.md` |
| Roadmap & phase gates | `05-roadmap.md` |
| Perbedaan implementasi OS, izin, fallback | `06-cross-platform-implementation.md` |
| Risiko & mitigasi | `07-risks.md` |
| Kriteria penerimaan MVP | `08-mvp-acceptance-criteria.md` |
| Bukti verifikasi per phase | `reports/phase-1-verification.md`, `reports/phase-2-verification.md`, `reports/phase-3-verification.md`, `reports/phase-4-verification.md`, `reports/phase-6-linux-readiness.md` |

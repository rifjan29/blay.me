# 01 — Software Requirements Specification (SRS) — blay.me

- **Versi:** 0.1 (Draft untuk persetujuan)
- **Tanggal:** 2026-12-18
- **Stack:** Tauri 2 · Rust · React + TypeScript · Tailwind CSS · SQLite · Recharts · Lucide Icons
- **Referensi:** `docs/00-requirements-analysis.md`, `docs/02-architecture.md`, `docs/06-cross-platform-implementation.md`, `docs/08-mvp-acceptance-criteria.md`

---

## 1. Pendahuluan

### 1.1 Tujuan

Dokumen ini mendefinisikan kebutuhan fungsional dan non-fungsional blay.me — aplikasi desktop lokal untuk memantau kesehatan perangkat, memahami waktu layar, mengingatkan istirahat, dan menyediakan mode relaksasi — agar dapat diimplementasikan, diuji, dan diterima secara objektif.

### 1.2 Ruang Lingkup

Aplikasi native lintas OS (Linux, Windows, macOS) yang berjalan di background dengan sistem tray dan widget melayang. MVP mencakup Domain A–F (Desktop Core, System Monitoring, Digital Wellbeing, Recommendation, Relaxation, Local Data), Floating Widget, Theme System, serta keamanan/privacy. Docker monitoring, developer companion, dan network diagnostics berada di luar MVP (Phase 5).

### 1.3 Definisi

| Istilah | Arti |
|---|---|
| **Snapshot** | Kumpulan pembacaan metrik pada satu titik waktu, tiap sensor berupa `Available(value)` atau `Unavailable(reason)`. |
| **Screen time / Active time** | Waktu saat sesi tidak terkunci, perangkat bangun, dan ada input pengguna dalam ambang idle. Berbeda dari uptime. |
| **Idle** | Kondisi tidak ada input selama ≥ ambang idle (default 60 detik), dideteksi lewat API idle OS. |
| **Break session** | Sesi istirahat terjadwal/tercatat dengan durasi terencana dan aktual. |
| **Focus session** | Sesi fokus yang dimulai pengguna dan dihitung hanya saat state Active. |
| **MVP** | Rilis v0.1.0: Phase 1–4 + gate Phase 6 yang ditetapkan di `08-mvp-acceptance-criteria.md`. |
| **Preset tema** | Kombinasi bernama dari color theme + surface style: Dark Glass, Light Glass, Neon Accent. |
| **Capability** | Dukungan nyata suatu sensor/fitur pada OS/perangkat saat runtime (`system.capabilities`). |

### 1.4 Prioritas

- **MUST** — wajib ada dan lulus acceptance criteria untuk MVP.
- **SHOULD** — direncanakan untuk MVP; boleh ditunda hanya dengan persetujuan dan dicatat.
- **COULD** — opsional, hanya jika tidak mengganggu stabilitas.
- **POST-MVP** — di luar MVP (Phase 5 atau setelahnya).

Setiap requirement punya metode verifikasi: **UT** (Rust unit test), **FT** (frontend test), **IT** (integration test), **MT** (manual/matrix test), **B** (benchmark/audit).

---

## 2. Gambaran Umum

### 2.1 Perspektif Produk

blay.me adalah aplikasi desktop mandiri yang menggantikan kombinasi task manager + screen-time tracker + break reminer + relax player, dengan tetap ringan dan privat. Seluruh data disimpan lokal; tidak ada komunikasi jaringan pada runtime.

### 2.2 Arsitektur Ringkas

- **Frontend (React/TS)** hanya merender UI berdasarkan state yang diterima via IPC; tidak memanggil API OS secara langsung.
- **Backend Rust** memiliki engine domain (`blay-monitoring`, `blay-wellbeing`, `blay-recommendations`, `blay-storage`) dan adapter OS (`blay-platform`).
- **Tauri shell (`src-tauri`)** adalah composition root: window, tray, capability, IPC, event, lifecycle.
- Detail: `02-architecture.md` dan ADR-0001 s.d. ADR-0012.

### 2.3 Asumsi & Ketergantungan

- Tauri 2 + WebKitGTK (Linux), WebView2 (Windows), WKWebView (macOS).
- SQLite di-embed melalui `rusqlite` (fitur `bundled`).
- Sensor OS dibaca tanpa hak root/admin; fitur yang butuh privilege tetap Unavailable di MVP.
- Bahasa UI Inggris; kode dan dokumentasi konsisten dengan istilah teknis Inggris.

---

## 3. Kebutuhan Fungsional

### 3.1 Domain A — Desktop Core (CORE)

| ID | Kebutuhan | Prioritas | Verifikasi |
|---|---|---|---|
| CORE-01 | Hanya satu instance per user. Menjalankan ulang aplikasi memunculkan/memfokuskan instance yang ada (dashboard atau widget). | MUST | IT, MT |
| CORE-02 | Ikon sistem tray dengan menu: Open Dashboard, Show/Hide Widget, tampilkan status ringkas (screen time hari ini), Pause/Resume tracking (opsional cepat), dan Quit. | MUST | MT |
| CORE-03 | Aplikasi dapat mendaftarkan autostart saat login; default OFF dan hanya aktif atas pilihan pengguna. | MUST | IT, MT |
| CORE-04 | Menutup dashboard tidak menghentikan aplikasi; aplikasi tetap hidup di tray/widget. Quit hanya lewat menu Quit atau aksi eksplisit. Shutdown menghentikan scheduler dan mem-flush state ke SQLite dalam ≤ 2 detik. | MUST | IT, MT |
| CORE-05 | Geometri window dashboard dan widget (posisi, ukuran, monitor asal) dipersist dan divalidasi saat startup: jika monitor tidak ada, window ditempatkan ke monitor utama dengan ukuran yang masih valid. | MUST | UT, MT |
| CORE-06 | Window dashboard/relax mendukung minimize/maximize/close native OS. Minimize dashboard dapat dikonfigurasi untuk kembali ke widget. | MUST | MT |
| CORE-07 | Widget memiliki opsi Always on Top (default ON) yang dapat diubah; status tersimpan. | MUST | MT |
| CORE-08 | Notifikasi native OS untuk pengingat istirahat; aplikasi menangani status izin yang ditolak dengan UI penjelasan dan tetap menampilkan pengingat in-app. | MUST | MT |
| CORE-09 | Aplikasi bereaksi terhadap event lock/unlock dan suspend/resume OS untuk menghentikan/melanjutkan penghitungan aktif. | MUST | UT, MT |
| CORE-10 | Mode tampilan dapat dipilih: **Floating widget**, **Tray-only**, dan **Auto-hide** (widget muncul saat tidak ada aplikasi fullscreen; perilaku per OS di `06`). | MUST | MT |
| CORE-11 | Perubahan setting yang memengaruhi scheduler (interval, tracking on/off, mode tampilan) berlaku tanpa restart dan tanpa meninggalkan task ganda. | MUST | IT |

### 3.2 Floating Widget System (WIDGET)

| ID | Kebutuhan | Prioritas | Verifikasi |
|---|---|---|---|
| WIDGET-01 | **Compact mode**: widget horizontal satu baris menampilkan aktif screen time hari ini, CPU %, RAM % (jika lebar cukup), baterai % (atau N/A), tombol cepat Relax, Hide, Expand. | MUST | FT, MT |
| WIDGET-02 | Widget dapat dipindahkan (drag) dan posisinya disimpan (lihat batasan Wayland di `06`). | MUST | MT |
| WIDGET-03 | Widget dapat di-resize (drag tepi kanan atau preset Compact/Standard/Wide) dengan batas lebar 320–640 px logis; ukuran disimpan. | MUST | FT, MT |
| WIDGET-04 | Opacity widget dapat diatur 60–100% dan disimpan; berlaku pada konten widget. | MUST | FT, MT |
| WIDGET-05 | Widget dapat disembunyikan ke tray dan ditampilkan kembali dari tray. | MUST | MT |
| WIDGET-06 | Klik badan widget (bukan tombol/handle) membuka dashboard; drag tidak memicu expand; tombol Expand, Relax, dan Hide tidak memicu expand. | MUST | FT, MT |
| WIDGET-07 | Update telemetri berkala **tidak pernah** memanggil fokus/raise terhadap window widget dan tidak mengubah posisi/z-order. | MUST | IT, MT |
| WIDGET-08 | Multi-monitor: widget diingat pada monitor asal; drag mengizinkan pindah monitor; saat monitor dilepas, posisi dikoreksi agar tetap terlihat. | MUST | UT, MT |
| WIDGET-09 | **Auto-hide**: bila OS menyediakan deteksi foreground fullscreen, widget disembunyikan saat aplikasi lain fullscreen dan muncul kembali setelahnya. Jika deteksi tidak tersedia (mis. Wayland), fitur ditandai tidak tersedia dan widget mengikuti toggle manual/mode pengguna. | SHOULD | MT |
| WIDGET-10 | Saat widget/dashboard tersembunyi, frontend menghentikan animasi dan tidak menjalankan timer UI; event telemetri tidak dikirim ke window yang tidak terlihat. | MUST | IT, B |
| WIDGET-11 | Sensor yang tidak tersedia ditampilkan sebagai `N/A` dengan tooltip alasan, bukan 0%. | MUST | FT |

### 3.3 Theme System (THEME)

| ID | Kebutuhan | Prioritas | Verifikasi |
|---|---|---|---|
| THEME-01 | Tiga preset tema bawaan: **Dark Glass**, **Light Glass**, **Neon Accent**, plus opsi **System** (mengikuti prefers-color-scheme → Light Glass/Dark Glass). | MUST | FT |
| THEME-02 | Arsitektur token dua-sumbu: color theme (dark/light/neon) × surface style (glass/flat/clay). Sumbu surface disediakan sebagai kustomisasi bila D-01 disetujui. | SHOULD | FT |
| THEME-03 | Seluruh warna, shadow, radius, blur, tipografi berasal dari token; tidak ada literal warna di komponen. Dilanggar = test/CI gagal. | MUST | FT, CI |
| THEME-04 | Mengganti tema berlaku langsung tanpa restart dan dipersist ke SQLite; tema aktif diterapkan sebelum paint pertama (tanpa flash tema salah). | MUST | IT, MT |
| THEME-05 | Settings menampilkan preview miniature tiap tema dan surface style yang dirender dengan token aslinya. | MUST | FT, MT |
| THEME-06 | Setiap kombinasi tema mendefinisikan set token yang lengkap dan identik; kekurangan token terdeteksi test. | MUST | FT |
| THEME-07 | Kontras teks utama/sekunder terhadap permukaan memenuhi WCAG AA; fokus keyboard terlihat. | MUST | FT, MT |
| THEME-08 | Preferensi color theme dan surface style disimpan pada tabel `themes` (bawaan di-seed) dan dirujuk dari `settings`. | MUST | IT |
| THEME-09 | Menghormati `prefers-reduced-motion`: transisi/animasi non-esensial dinonaktifkan. | SHOULD | FT |

### 3.4 System Monitoring Engine (MON)

| ID | Kebutuhan | Prioritas | Verifikasi |
|---|---|---|---|
| MON-01 | CPU: total usage %, dan frekuensi CPU bila tersedia. Per-core opsional. | MUST (usage) / SHOULD (freq) | UT, IT |
| MON-02 | Memori: RAM terpakai/total, swap terpakai/total; deteksi ZRAM bila tersedia. | MUST | UT, IT |
| MON-03 | GPU: usage % dan suhu bila tersedia; jika tidak → Unavailable. | SHOULD (best-effort) | UT, MT |
| MON-04 | Suhu (package/core) dan fan RPM bila tersedia via sensor OS; jika tidak → Unavailable. | SHOULD (best-effort) | UT, MT |
| MON-05 | Storage: total/terpakai per volume fisik utama (minimal root/home); disk health (SMART) bila tersedia tanpa privilege. | MUST (usage) / SHOULD (health) | UT, MT |
| MON-06 | Baterai: persentase, status charging, health % dan cycle count bila tersedia; power draw bila tersedia. Perangkat tanpa baterai → Unavailable. | MUST (persen/status) / SHOULD (health, power) | UT, MT |
| MON-07 | Jaringan: daftar interface aktif, status link, throughput rx/tx per detik (bukan hanya total counter). Nama SSID tidak dikumpulkan. | MUST | UT, IT |
| MON-08 | Proses: daftar top-N (default 5) berdasarkan CPU dengan nama proses dan pemakaian CPU/RAM; **tanpa command line/argumen**. | MUST | UT, IT |
| MON-09 | Uptime sistem diambil dari OS dan ditampilkan terpisah dari screen time. | MUST | UT |
| MON-10 | Setiap sensor dibungkus `SensorValue<T>` = Available(value) \| Unavailable(reason code + pesan singkat). Provider tidak pernah mengarang nilai. | MUST | UT, IT |
| MON-11 | Interval polling per grup dapat dikonfigurasi dengan batas minimum: CPU/RAM 1–60 dtk (default 2–3), baterai 10–600 dtk (default 30), storage 30–3600 dtk (default 60), suhu 2–60 dtk (default 5), jaringan 1–60 dtk (default 3). | MUST | UT, FT |
| MON-12 | Hanya satu scheduler yang memiliki semua polling; tidak ada polling duplikat dari frontend. Perubahan konfigurasi membatalkan task lama dengan bersih sebelum memulai yang baru. | MUST | IT |
| MON-13 | Ring buffer in-memory menyimpan sampel real-time terbatas (default 180 sampel untuk CPU/network) untuk grafik; sampel tidak ditulis langsung ke DB. | MUST | UT, IT |
| MON-14 | Agregasi persisten: satu baris `system_snapshots` per menit (avg/min/max), rollup per jam, dan `daily_statistics` per hari; retensi diatur pengguna dalam batas aman. | MUST | IT |
| MON-15 | Saat tidak ada window terlihat, sampling dikurangi ke mode latar (default: CPU/RAM 30 dtk, sensor lingkungan dilewati, baterai tetap sesuai interval) dan event tidak dikirim ke UI. | MUST | UT, B |
| MON-16 | `get_capabilities` melaporkan ketersediaan tiap fitur/sensor + alasan bila tidak tersedia, untuk ditampilkan di UI/Settings. | MUST | IT, FT |

### 3.5 Digital Wellbeing Engine (WELL)

| ID | Kebutuhan | Prioritas | Verifikasi |
|---|---|---|---|
| WELL-01 | Active time dihitung hanya ketika: sesi tidak terkunci, perangkat tidak sleep/suspend, dan idle OS < ambang idle (default 60 dtk, dapat diatur 30–600 dtk). | MUST | UT, IT |
| WELL-02 | Idle dideteksi memakai API idle native OS. Tidak ada hook keyboard/mouse, tidak ada pencatatan input, tidak ada screenshot/screen recording. | MUST | Audit, MT |
| WELL-03 | Saat idle ≥ ambang: akumulasi aktif berhenti dan durasi idle dihitung mulai dari waktu idle OS; saat input kembali, akumulasi aktif berlanjut. | MUST | UT |
| WELL-04 | Saat lock/sleep/suspend: akumulasi aktif berhenti. Jika terjadi lompatan waktu (gap > 2× interval tick + margin), gap diperlakukan sebagai tidak aktif, bukan waktu aktif. | MUST | UT |
| WELL-05 | Screen time harian dihitung per hari kalender lokal dari total active seconds; uptime tidak pernah dipakai sebagai screen time. Pergantian hari, DST, dan perubahan zona waktu ditangani tanpa double count. | MUST | UT, IT |
| WELL-06 | Sesi aktivitas/idle/locked disimpan sebagai interval di `activity_sessions` dan direkonsiliasi saat startup/shutdown. | MUST | IT |
| WELL-07 | Focus session: pengguna dapat Start/Stop; hanya waktu Active yang dihitung; sesi tersimpan. Focus ticker tidak memaksa UI tetap terjaga dan tidak menonaktifkan lock/sleep. | MUST | UT, FT |
| WELL-08 | Break reminder terjadwal berdasarkan akumulasi waktu aktif sejak break/snooze terakhir; default setiap 50 menit aktif (dapat 15–180 menit), durasi break default 5 menit (dapat 2–30 menit). | MUST | UT, FT |
| WELL-09 | Pengingat menampilkan notifikasi native + toast in-app (jika window terlihat) dengan aksi: Start Break (masuk Relax/break timer), Snooze (default 10 menit), Dismiss. | MUST | FT, MT |
| WELL-10 | Pengguna dapat mematikan notifikasi break, memilih durasi snooze, dan menunda pengingat saat jam kerja (quiet hours) opsional. | MUST (disable + snooze) / COULD (quiet hours) | FT |
| WELL-11 | Jika OS menyediakan informasi Do Not Disturb/Focus, pengingat tidak dijadwalkan selama DND. Jika tidak tersedia, keterbatasan ditampilkan. | SHOULD | MT |
| WELL-12 | Tracking aktivitas dapat dinonaktifkan total; saat OFF: sampling idle dihentikan, tidak ada penulisan `activity_sessions`/`daily_statistics`, dan status jelas terlihat di tray/UI. Riwayat aktivitas dapat dihapus pengguna. | MUST | IT, FT |
| WELL-13 | Statistik harian dan mingguan (7 hari) tersedia: active time, idle time, focus time, break selesai, dan timeline per jam hari ini. | MUST | IT, FT |
| WELL-14 | Sesi break dicatat di `break_sessions` (planned, actual, status: completed/skipped/snoozed/interrupted, source: reminder/manual). | MUST | IT |
| WELL-15 | Fokus/break tidak pernah mengubah setting sistem, mengunci layar, atau memaksa fullscreen tanpa aksi pengguna. | MUST | Audit |

### 3.6 Relaxation Engine (RELAX)

| ID | Kebutuhan | Prioritas | Verifikasi |
|---|---|---|---|
| RELAX-01 | Mode Relax membuka window fullscreen landscape berisi background prosedural (minimal 5 scene: forest, mountain, ocean, rain, lake) dan kontrol HUD. | MUST | FT, MT |
| RELAX-02 | Audio player menyediakan minimal 4 pilihan (lo-fi chords, rain, ocean waves, breeze) yang dihasilkan secara prosedural di perangkat; tidak ada streaming/jaringan. | MUST | FT |
| RELAX-03 | Audio **tidak pernah** berputar otomatis: hanya mulai setelah aksi klik eksplisit pengguna; status default paused. | MUST | FT, MT |
| RELAX-04 | Kontrol: play/pause, pilihan soundscape, volume 0–100%, pilihan scene, timer countdown (default = durasi break), reset timer, exit (tombol + Esc). | MUST | FT |
| RELAX-05 | Exit menghentikan seluruh node audio, timer, dan interval; tidak ada suara yang tersisa atau task menggantung. | MUST | UT (engine), FT |
| RELAX-06 | Saat dimulai dari pengingat break, sesi break dikaitkan dan diperbarui saat selesai/exit. | MUST | IT |
| RELAX-07 | Timer dijeda selama sistem suspend dan dilanjutkan saat resume; timer tidak mengandalkan drift `setInterval` UI sebagai sumber kebenaran (dihitung dari timestamp). | SHOULD | UT, MT |

### 3.7 Recommendation Engine (REC)

| ID | Kebutuhan | Prioritas | Verifikasi |
|---|---|---|---|
| REC-01 | Rule-based engine deterministik dan berversi (`ruleset_version`); input = snapshot terbaru + ringkasan historis yang tersedia. | MUST | UT |
| REC-02 | Output memiliki kategori **Good, Normal, Warning, Critical, Unavailable** untuk tiap dimensi dan keseluruhan; dimensi tanpa data = Unavailable. | MUST | UT |
| REC-03 | **Device Health Score** 0–100 dihitung dari sub-score berbobot: CPU 20, RAM 20, Termal 20, Storage 15, Baterai 15, Wellbeing 10. Dimensi Unavailable dikeluarkan dan bobot dinormalisasi ulang. Jika coverage < 60% (atau dimensi wajib CPU/RAM/storage tidak tersedia), tampilkan "Insufficient data" alih-alih skor. | MUST | UT |
| REC-04 | UI menampilkan breakdown transparan: nilai, status, bobot efektif, kontribusi, dan alasan; skor dilabeli indikatif ("indicative, not a hardware diagnostic"). | MUST | FT |
| REC-05 | Rekomendasi berisi: judul, severity, fakta pendukung, saran tindakan, dan dimensi sumber. Tidak ada aksi otomatis. | MUST | UT, FT |
| REC-06 | Rule MVP minimal: (a) rata-rata CPU tinggi berkelanjutan; (b) RAM tinggi + proses dominan; (c) suhu tinggi (warning/critical); (d) storage hampir penuh; (e) battery health rendah / baterai lemah; (f) durasi aktif panjang tanpa break. | MUST | UT |
| REC-07 | Ambang batas tersedia beserta default dan dapat dikonfigurasi (minimal lewat konstanta terdokumentasi; UI opsional). | MUST | UT |
| REC-08 | Rekomendasi/peringatan dibatasi lajunya (tidak spam): peringatan Critical yang sama tidak dikirim ulang sebelum jendela cooldown (default 15 menit). | SHOULD | UT |

### 3.8 Local Data Engine (DATA)

| ID | Kebutuhan | Prioritas | Verifikasi |
|---|---|---|---|
| DATA-01 | Database SQLite di direktori app data OS, mode WAL, foreign keys ON, busy_timeout; file hanya dapat diakses user. | MUST | IT |
| DATA-02 | Skema mencakup minimal: `schema_migrations`, `settings`, `themes`, `system_snapshots`, `daily_statistics`, `activity_sessions`, `break_sessions`, `notification_history`, dan `hourly_statistics` (rollup). | MUST | IT |
| DATA-03 | Migrasi berversi, transaksional, idempotent; test untuk DB baru, DB yang sudah terisi, dan migrasi gagal/rollback. | MUST | IT |
| DATA-04 | Index pada kolom waktu/periode yang dipakai query (mis. `system_snapshots(ts)`, `activity_sessions(day_key, started_at)`, `break_sessions(started_at)`, `notification_history(ts)`). | MUST | IT |
| DATA-05 | Semua query memakai prepared statement dengan binding parameter; tidak ada interpolasi string. | MUST | Review, UT |
| DATA-06 | Retensi dapat dikonfigurasi dan dijalankan berkala (default: snapshot mentah 7 hari, rollup per jam 90 hari, harian 365 hari, notifikasi 90 hari, sesi aktivitas 365 hari). Pembersihan mengosongkan ruang secara terbatas (incremental vacuum / pragma terkendali). | MUST | IT |
| DATA-07 | Backup: manual + opsional harian ke direktori app data, N backup terakhir, memakai mekanisme backup SQLite yang konsisten; restore memvalidasi integritas sebelum menukar file (dengan restart atau reconnect). | SHOULD | IT |
| DATA-08 | Saat startup `quick_check` dijalankan; bila DB korup, file dikarantina (tidak dihapus diam-diam), DB baru dibuat, dan pengguna diberi tahu. | SHOULD | IT |
| DATA-09 | Satu writer (actor/thread) untuk semua penulisan; batch dalam transaksi; tidak ada penulisan per tick sensor. | MUST | IT, B |
| DATA-10 | Tidak ada data sensitif yang disimpan: tidak ada judul jendela, URL, isi input, screenshot, command line proses, SSID Wi-Fi, atau identifier perangkat keras permanen. Daftar tabel + kolom ditinjau di audit privasi. | MUST | Audit, IT |
| DATA-11 | Pengguna dapat menghapus riwayat (wellbeing/metrics/notifications) dan seluruh data dari Settings; aksi bersifat eksplisit dan mengonfirmasi. | MUST | IT, FT |
| DATA-12 | Rollup harian memakai hari kalender lokal; perubahan DST/timezone tidak menggandakan atau menghilangkan data (berbasis timestamp UTC + `day_key` lokal yang dihitung saat flush). | MUST | UT |

### 3.9 Security & Privacy Requirements (SEC)

| ID | Kebutuhan | Prioritas | Verifikasi |
|---|---|---|---|
| SEC-01 | Tidak ada network request runtime untuk fungsi aplikasi (termasuk font/aset/audio); CSP ketat; tidak ada plugin HTTP/WebSocket/upload. | MUST | Audit, MT (sandbox tanpa jaringan) |
| SEC-02 | Tidak ada telemetry, akun, analytics, crash reporting eksternal, atau cloud dependency. | MUST | Audit |
| SEC-03 | Capability Tauri minimal per window; tidak ada plugin shell, fs, process, http yang diekspos ke frontend; akses OS hanya via command Rust bertipe. | MUST | Audit, IT |
| SEC-04 | Semua input IPC divalidasi: tipe ketat, enum tertutup, batas rentang angka/panjang string, tolak field tak dikenal; command memverifikasi label window pemanggil. | MUST | UT, IT |
| SEC-05 | Tidak ada eksekusi shell/command sewenang-wenang, tidak ada remote command execution, tidak ada pemuatan kode eksternal. | MUST | Audit |
| SEC-06 | Tidak ada keylogging, screenshot, screen recording, pembacaan judul jendela, atau inspeksi isi aplikasi lain. Auto-hide fullscreen hanya membaca status/bounds window bila API OS mengizinkan tanpa Screen Recording. | MUST | Audit, MT |
| SEC-07 | Tidak ada auto-optimization: aplikasi tidak mematikan proses, mengubah governor/registry, atau menghapus file pengguna. | MUST | Audit |
| SEC-08 | Log lokal terbatas (rotasi, retensi, default level INFO), tidak memuat data sensitif; tidak dikirim ke mana pun. | MUST | Audit |
| SEC-09 | Dependensi diminimalkan, lockfile di-commit, `cargo audit`/`cargo deny` dan `npm audit` bersih dari high/critical sebelum rilis; review berkala. | MUST | CI |
| SEC-10 | Fitur yang butuh root/admin (mis. SMART, sebagian sensor) tetap Unavailable; tidak ada elevasi otomatis/UAC prompt. | MUST | Audit, MT |
| SEC-11 | Konten dari OS (nama proses, pesan error) dirender sebagai teks; tidak ada `dangerouslySetInnerHTML`/`eval`; CSP melarang inline script. | MUST | Audit, CI |
| SEC-12 | File database dan backup dibuat dengan izin user-only; backup tidak meninggalkan direktori app data tanpa aksi eksplisit pengguna. | MUST | Audit |
| SEC-13 | Auto-update berjaringan bukan bagian MVP; pembaruan dilakukan manual oleh pengguna. | MUST | Audit |

---

## 4. Kebutuhan Non-Fungsional (NFR)

### 4.1 Performa (PERF) — target diuji, bukan klaim

| ID | Kebutuhan | Verifikasi |
|---|---|---|
| PERF-01 | Mode idle widget-only/tray-only pada perangkat referensi: total RSS proses aplikasi (semua proses WebView + main) target 50–100 MB; hasil aktual dilaporkan apa adanya. | B |
| PERF-02 | Rata-rata CPU idle ≤ 1% selama 10 menit (target mendekati 0%), tanpa animasi saat tersembunyi. | B |
| PERF-03 | Rata-rata steady-state DB write ≤ ~2 transaksi/menit (snapshot agregat 1/menit + flush event). | B, IT |
| PERF-04 | Startup sampai tray siap < 2 detik (p95) di hardware referensi. | B |
| PERF-05 | Membuka dashboard pertama kali (lazy load + Recharts) < 800 ms setelah window tampil pada hardware referensi. | B |
| PERF-06 | Konsumsi baterai tidak signifikan: tidak ada polling lebih cepat dari batas minimum; mode latar mengurangi sampling. | B, MT |

### 4.2 Reliabilitas (REL)

| ID | Kebutuhan | Verifikasi |
|---|---|---|
| REL-01 | Kegagalan membaca sensor tidak membuat panic/crash; dikembalikan sebagai Unavailable dan dicoba ulang pada jadwal berikutnya. | UT, IT |
| REL-02 | Semua fitur yang tidak didukung OS/perangkat menurun secara graceful (N/A + alasan), bukan error fatal. | MT |
| REL-03 | Shutdown bersih: semua task di-cancel, channel ditutup, DB di-checkpoint; tidak ada proses/thread menggantung. | IT |
| REL-04 | Soak 72 jam (termasuk ganti tema, sleep/resume, buka/tutup dashboard): RSS stabil (kenaikan < 10% setelah warm-up), DB bounded sesuai retensi. | B |
| REL-05 | Tidak ada task polling ganda setelah perubahan setting berulang; jumlah task aktif terverifikasi di test. | IT |
| REL-06 | Aplikasi tetap berfungsi bila DB sementara tidak bisa ditulis (disk penuh/read-only): monitoring UI tetap jalan, error dicatat dan diberi notifikasi; tidak crash loop. | IT |

### 4.3 Portabilitas (PORT)

| ID | Kebutuhan | Verifikasi |
|---|---|---|
| PORT-01 | Build dan test lulus di Linux x64, Windows x64, macOS (arm64; x64 bila tersedia di CI). | CI |
| PORT-02 | Perbedaan API OS diisolasi di `blay-platform`; crate domain tidak memuat `#[cfg(windows)]`/API OS langsung. | Review, CI |

### 4.4 Aksesibilitas (A11Y) & UX

| ID | Kebutuhan | Verifikasi |
|---|---|---|
| A11Y-01 | Semua kontrol dapat dijangkau keyboard dengan fokus terlihat; widget dan toast memiliki nama aksesibel (`aria-label`, role). | FT, MT |
| A11Y-02 | Teks memenuhi kontras AA pada semua tema; informasi status tidak hanya dibedakan lewat warna (ada teks/ikon). | FT |
| A11Y-03 | `prefers-reduced-motion` dihormati. | FT |
| A11Y-04 | Setiap state memuat: loading, empty, error, unavailable ditangani secara eksplisit dan tidak membingungkan. | FT, MT |

### 4.5 Maintainability & Observability (MAINT)

| ID | Kebutuhan | Verifikasi |
|---|---|---|
| MAINT-01 | Batas modul dijaga (file tidak monolitik; domain terpisah di crate berbeda); lint Rust (clippy, fmt) dan TypeScript strict + ESLint lulus. | CI |
| MAINT-02 | ADR untuk keputusan arsitektur; README build/test per OS; kontrak IPC terdokumentasi. | Review |
| MAINT-03 | Logging terstruktur lokal (`tracing`) dengan level, rotasi, dan retensi; tersedia info diagnostik tanpa data sensitif. | Review |

---

## 5. Antarmuka Eksternal

### 5.1 Antarmuka Pengguna
- Dashboard: sidebar (Overview, Wellbeing, Settings), konten sesuai `00` dan referensi.
- Widget compact; window Relax fullscreen; tray menu; notifikasi native; dialog konfirmasi untuk aksi destruktif (hapus data).

### 5.2 Antarmuka IPC (ringkas)
- **Commands** (frontend → Rust): `bootstrap`, `get_snapshot`, `get_history(range)`, `get_capabilities`, `update_setting`, `set_theme`, `get_wellbeing_summary`, `list_processes(limit)`, `focus_start/stop`, `break_action`, `relax_session_start/end`, `delete_history`, `get_recommendations`, `show_window/hide_window`, `widget_set_geometry`, `backup_now` (SHOULD).
- **Events** (Rust → frontend): `telemetry:update`, `wellbeing:update`, `recommendations:update`, `theme:changed`, `app:toast`, `capabilities:update`, `window:mode`.
- Semua payload adalah tipe Rust `serde` dengan validasi; detail final di `02-architecture.md` dan kontrak di Phase 1.

### 5.3 Antarmuka Hardware/Sistem
- Hanya melalui trait `SystemProvider`, `IdleDetector`, `SessionMonitor`, `ForegroundMonitor` di `blay-core::ports`, diimplementasikan di `blay-platform`.

### 5.4 Antarmuka Jaringan
- **Tidak ada** pada MVP. Tidak ada port listen, tidak ada HTTP client, tidak ada DNS, tidak ada socket keluar.

---

## 6. Kebutuhan Data & Privasi (ringkas)

- **Disimpan:** setting, preset tema, snapshot agregat per menit, rollup per jam, statistik harian, interval aktivitas (tanpa isi input), sesi break/focus, riwayat notifikasi (kategori + status aksi).
- **Tidak pernah disimpan/dikumpulkan:** isi keyboard/mouse, screenshot, rekaman layar, judul jendela, URL/riwayat browser, command line proses, SSID, serial/IMEI, lokasi, identitas akun.
- **Kontrol pengguna:** opt-out tracking, hapus riwayat, hapus semua data, backup/restore lokal.

---

## 7. Matriks Traceability (ringkas)

| Domain | Phase | Dokumen verifikasi |
|---|---|---|
| CORE, WIDGET, THEME (dasar) | Phase 2 | 08-MVP-AC |
| MON, DATA (dasar) | Phase 2 | 08-MVP-AC |
| WELL, RELAX | Phase 3 | 08-MVP-AC |
| REC, DATA (rollup & retensi lanjutan) | Phase 4 | 08-MVP-AC |
| SEC, PERF, REL, PORT (gate) | Phase 6 + berkelanjutan | 08-MVP-AC, 07-risks |
| Docker, developer companion, network diagnostics | Phase 5 (POST-MVP) | Roadmap |

---

## 8. Kriteria Verifikasi Umum

Sebuah requirement hanya boleh ditandai selesai jika: (1) diimplementasikan, (2) memiliki test otomatis yang relevan atau langkah manual terdokumentasi dengan hasil, (3) tidak ada test lain yang regresi, dan (4) acceptance criteria terkait di `08-mvp-acceptance-criteria.md` terpenuhi.

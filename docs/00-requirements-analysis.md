# 00 — Analisis Kebutuhan & Audit Referensi UI

- **Produk:** blay.me — *"Your laptop. Your rhythm."*
- **Status:** Draft perencanaan — **menunggu persetujuan** sebelum Phase 1
- **Versi:** 0.1 · **Tanggal:** 2026-12-18
- **Referensi desain:** `/home/whoami/Downloads/blay.me — Personal Desktop Companion.jsx` (2.807 baris)

---

## 1. Ringkasan Produk

blay.me adalah **Personal Desktop Companion** native untuk Linux, Windows, dan macOS. Aplikasi berjalan di background, menampilkan widget ringan di desktop, memantau kesehatan perangkat dari data sensor nyata, membantu pengguna mengelola waktu layar dan istirahat, serta menyediakan mode relaksasi.

**Prinsip produk yang mengikat seluruh keputusan teknis:**

1. **Local-first** — semua data di SQLite lokal; tidak ada akun, cloud, atau telemetry.
2. **Privacy-first by architecture** — tidak ada keylogging, screenshot, perekaman layar, perekaman judul jendela, atau pembacaan isi input. Yang diukur hanya metrik agregat melalui API OS.
3. **Honest telemetry** — sensor yang tidak tersedia = `Unavailable`/`N/A` dengan alasan; **tidak pernah** ada angka palsu.
4. **Non-intrusive** — tidak merebut fokus keyboard saat refresh, tidak menutupi pekerjaan, menghormati fullscreen/DND sejauh terdeteksi.
5. **Do not act without consent** — tidak ada optimasi otomatis, kill process, atau perubahan sistem. Rekomendasi bersifat informatif.
6. **Resource-efficient** — polling adaptif, ring buffer, agregasi sebelum menulis DB.
7. **Graceful degradation lintas OS** — setiap platform punya keterbatasan berbeda yang didokumentasikan dan diuji.

---

## 2. Audit Referensi UI (`blay.me — Personal Desktop Companion.jsx`)

### 2.1 Sifat file referensi

- Satu file React (`App` + komponen lokal), menggunakan Tailwind utility classes, inline `style`, `lucide-react`, dan Web Audio API.
- **Seluruh data adalah simulasi prototipe**: `setInterval` dengan `Math.random()` untuk CPU/RAM/suhu/fan/GPU/network; array statis untuk `topApps` (VS Code, Zed, Chrome, Docker Engine), Docker containers (`postgres-dev`, `redis-cache`, `worker-queue`), `hourlyActivity`, dan teks insight. Nama perangkat "ThinkPad X1 Carbon", "Linux 6.11 · Wayland", serta beberapa kartu (Storage, Battery, dsb.) juga statis.
- **Tidak boleh ada satu pun data simulasi/statis ini yang masuk ke produksi.** Sesuai aturan proyek, mock hanya boleh hidup di test/fixture atau mode demo debug yang ditandai jelas.

### 2.2 Inventaris fitur referensi dan keputusan produksi

| Area di referensi | Apa yang ada | Keputusan produksi |
|---|---|---|
| Tema | `COLOR_THEMES` (dark, light, neon) × `SURFACE_STYLES` (glass, flat, clay) = 9 kombinasi; token di-resolve oleh `resolveTheme()` | Arsitektur token dua-sumbu dipertahankan. Tiga preset utama: **Dark Glass, Light Glass, Neon Accent**. Sumbu surface (Glass/Flat/Clay) dipertahankan sebagai opsi lanjutan (lihat D-01). Namun beberapa warna masih hardcoded inline di komponen (mis. HUD Relax, `<option>`, `divide-y`) — di produksi **wajib** token. |
| Window / layout | Sidebar (Overview, Wellbeing, Settings, Design System), header perangkat + HealthRing + tombol Relax + Minimize; kartu Overview (CPU, Memory+Thermal/Fan, Network, GPU, Storage, Battery), Top Applications, Docker Containers | Sidebar produksi: Overview, Wellbeing, Settings. **Design System = dev-only**, bukan navigasi pengguna. Kartu Docker = Phase 5 (post-MVP). Data perangkat nyata dari provider. |
| Widget ringan | Elemen `fixed` dalam viewport, drag pointer, resize handle kanan (350–640px), preset ukuran compact/standard/wide, opacity 60–100%, hide, tombol expand/relax | Menjadi **window native Tauri** terpisah (frameless, transparan, always-on-top opsional). Perilaku drag/resize/opacity dipertahankan; batas & persistensi ditangani Rust. |
| Tab Wellbeing | Active Screen Time, Deep Focus, Break Countdown, timeline aktivitas per jam (statis), 3 kartu insight (statis) | Dihitung oleh **Wellbeing Engine** dari sesi aktivitas nyata; timeline dan insight diturunkan dari data; target harian dapat dikonfigurasi. |
| Settings | Preview kartu tema warna & surface, kontrol widget (posisi preset, opacity, ukuran, always-on-top, auto-hide fullscreen), System & Privacy (launch at startup, break notifications, monitoring interval 1/2/5s) | Dipertahankan sebagai Settings nyata; semua nilai dipersist ke SQLite. Interval monitoring diperluas sesuai grup metrik (SRS). |
| Toast break reminder | Toast kanan-bawah dengan aksi "Enter Relax Mode" dan "Snooze 10m" | Diganti kombinasi **native notification** (via plugin) + aksi in-app; snooze & riwayat notifikasi dipersist. |
| Relax Mode | Overlay fullscreen; 5 scene SVG prosedural (forest, mountain, ocean, rain, lake); `AmbientAudioEngine` Web Audio prosedural (Lo-fi chord drone, Forest Rain, Ocean Waves, Lake Breeze); countdown 5 menit; volume; play/pause; **audio paused default, mulai hanya lewat klik** | Dipertahankan sebagai window Relax native fullscreen. Audio prosedural = 0 aset pihak ketiga, 0 jaringan, lisensi bersih. Perlu tambahan: cleanup node, suspend handling, exit via Esc, pencatatan sesi. |
| Simulator di UI | Toggle "Auto-Hide Sim", "Sensor N/A", "Sensor Error Retry", toast | **Dihapus dari build produksi.** Keadaan unavailable/error berasal dari data nyata provider. Simulator hanya untuk test harness / mode dev yang ditandai. |
| Docker Containers | Daftar container statis | Tidak ada di MVP. Masuk **Phase 5** dengan desain keamanan khusus (socket Docker setara root). |
| Design System inspector | Katalog token, tipografi, tombol, badge, loading/empty/error state | Dev-only (atau dihapus dari build rilis); berguna sebagai living style guide saat pengembangan. |
| Data layer | Tidak ada; semua state React hilang saat reload | SQLite + migrasi + agregasi + retensi (lihat SRS/DATA dan ADR-0002/0005). |

### 2.3 Inkonsistensi yang harus diselesaikan

| # | Temuan | Resolusi yang diusulkan |
|---|---|---|
| 1 | Spesifikasi menyebut "Three Theme System: Dark Glass, Light Glass, Neon Accent", tetapi referensi memakai dua sumbu (3 warna × 3 surface = 9) | Token dua-sumbu tetap jadi fondasi; ekspos utama 3 preset. Surface style jadi kustomisasi lanjutan. Perlu persetujuan **D-01**. |
| 2 | Referensi menampilkan Docker dan Design System padahal Docker ada di Phase 5 | Docker ditunda ke Phase 5 (post-MVP); Design System dev-only. |
| 3 | Widget referensi hanya `position: fixed` di dalam viewport browser | Dipisah menjadi window native; koordinat, ukuran, opacity disimpan sebagai state window. |
| 4 | Referensi memakai `window.innerWidth` dan koordinat logical | Produksi memakai koordinat physical + validasi terhadap `available_monitors()` (DPI & multi-monitor). |
| 5 | Beberapa warna hardcoded di referensi | Token-only; ada test/CI check yang menolak literal warna di komponen. |
| 6 | Audio memakai `setInterval` + node Web Audio tanpa cleanup menyeluruh saat suspend/exit | Engine audio dengan lifecycle eksplisit (`start/pause/stop/dispose`), hanya aktif saat user gesture. |
| 7 | Referensi tidak punya mekanisme opt-out tracking | Wajib ada toggle "Activity tracking" yang benar-benar menghentikan sampling idle & penyimpanan aktivitas, plus hapus riwayat. |
| 8 | Bahasa UI referensi Inggris | UI produksi berbahasa Inggris (konsisten dengan referensi), string terpusat agar i18n mudah ditambah. |

---

## 3. Kebutuhan per Domain (ringkas — detail ber-ID di `01-srs.md`)

| Domain | Inti kebutuhan | Catatan MVP |
|---|---|---|
| **A. Desktop Core** | Tray, window lifecycle, single instance, autostart (opt-in), native notifications, lock/suspend/resume, window state | Semua MVP |
| **B. System Monitoring** | CPU, RAM/swap, GPU, suhu, fan, disk, battery, power, jaringan, proses, uptime; sensor tidak tersedia → N/A; polling adaptif; ring buffer + agregasi | GPU/disk-health/power consumption bersifat best-effort/unavailable dengan jujur |
| **C. Digital Wellbeing** | Active screen time, idle, focus, break reminder, daily/weekly stats, timeline; berbasis idle API OS | Idle API tidak seragam di Wayland → fallback terdokumentasi |
| **D. Recommendations** | Rule-based engine, health score transparan, kategori Good/Normal/Warning/Critical/Unavailable, rekomendasi tanpa aksi otomatis | MVP |
| **E. Relaxation** | Scene alam, audio prosedural, timer, fullscreen, kontrol audio; tanpa autoplay | MVP |
| **F. Local Data** | SQLite, migrasi berversi, index, transaksi, prepared statements, retensi, backup/recovery | MVP |
| **Widget & Window** | Compact widget, dashboard expand, mode tampilan (floating/tray-only/auto-hide), multi-monitor, auto-hide fullscreen | Auto-hide fullscreen best-effort per OS |
| **Tema** | 3 preset, token terpusat, live switch, persist, preview, system theme | MVP |
| **Keamanan** | Local-only, without network, capability ketat, validasi IPC, CSP, tanpa shell/fs bebas, audit dependensi | MVP, release gate |

---

## 4. Kebutuhan Non-Fungsional (target, bukan klaim)

| Aspek | Target awal | Catatan kejujuran |
|---|---|---|
| Memori idle (widget-only / tray-only) | 50–100 MB RSS total | WebView (WebKitGTK/WebView2/WKWebView) adalah komponen dominan. Target diuji dan dilaporkan; jika WebKitGTK melebihi target, dilakukan optimasi (lazy dashboard, chunk splitting) atau dicatat waiver sebelum rilis. |
| CPU idle | ~0% (≤1% rata-rata 10 menit) | Tanpa animasi saat window tersembunyi; timer hemat. |
| Tulis DB | ≤ ~2 transaksi/menit saat steady | Satu snapshot agregat per menit + flush event. |
| Startup ke tray | < 2 detik (p95, hardware referensi) | Diukur di Phase 6. |
| Soak test | 72 jam stabil, RSS growth < 10% setelah warm-up | Termasuk siklus sleep/resume dan ganti tema. |
| Keamanan | Tidak ada network egress runtime; tidak ada high/critical advisory | Diverifikasi dengan audit dependensi + uji tanpa jaringan. |
| Portabilitas | Linux (X11/Wayland), Windows 10/11 x64, macOS 12+ | Fitur yang tidak didukung tampil Unavailable dengan penjelasan. |

---

## 5. Batasan, Asumsi, dan Non-Goals

**Batasan**
- Stack wajib: Tauri 2, Rust backend, React + TypeScript, Tailwind CSS, SQLite, Recharts, Lucide.
- Tidak boleh memakai Electron selama Tauri mampu memenuhi kebutuhan.
- Tidak ada akses langsung frontend ke API sistem di luar kontrak IPC.
- Lingkungan kerja saat ini: Node v22.14.0 / npm 10.9.2 tersedia; **Rust toolchain (`cargo`/`rustc`) belum terpasang** dan WebKitGTK/Tauri Linux system deps belum diverifikasi → prasyarat Phase 1/2.

**Asumsi**
- Pengguna menjalankan aplikasi sebagai user biasa; tidak ada helper dengan hak root/admin pada MVP.
- Perangkat adalah laptop/desktop pribadi dengan arsitektur x64/arm64.
- Satu instance aplikasi per akun OS.

**Non-goals (MVP)**
- Akun, sinkronisasi cloud, telemetry, iklan, remote control/command execution.
- Auto-update berjaringan (distribusi manual di MVP).
- Keylogging, screenshot, screen recording, pembacaan konten aplikasi/jendela, riwayat browser.
- Optimasi otomatis (kill process, ubah governor, bersihkan disk otomatis).
- Docker monitoring, developer companion, network diagnostics (Phase 5, post-MVP).
- Custom theme editor (arsitektur disiapkan, UI tidak).
- Mobile/web app.

---

## 6. Keputusan yang Memerlukan Persetujuan

| ID | Pertanyaan | Usulan default |
|---|---|---|
| **D-01** | Apakah tiga tema berarti hanya 3 kombinasi, atau arsitektur dua-sumbu referensi (3 warna × 3 surface)? | Pertahankan dua-sumbu (9 set token); UI utama menampilkan 3 preset Dark Glass / Light Glass / Neon Accent, plus pemilih surface sebagai kustomisasi lanjutan. |
| **D-02** | Batas MVP | Phase 1–4 + release gate Phase 6 (QA/perf/keamanan/packaging). Phase 5 (Docker, dev companion, network diagnostics) = post-MVP v0.2. |
| **D-03** | Window chrome | Dashboard & Relax memakai dekorasi window native (risiko lintas OS terendah); widget frameless transparan. Custom titlebar ditunda. |
| **D-04** | Sumber audio Relax Mode | Prosedural Web Audio (tanpa aset, tanpa lisensi pihak ketiga, tanpa jaringan) seperti referensi. |
| **D-05** | Default autostart | OFF secara default (opt-in eksplisit), meski referensi menampilkan toggle ON. |
| **D-06** | Identifier aplikasi | `me.blay.desktop` (mempengaruhi path data & nama app). |
| **D-07** | Baseline OS | Linux Ubuntu 22.04+ X11/Wayland (GNOME/KDE/KDE best-effort), Windows 10/11 x64, macOS 12+ (arm64 & x64). |
| **D-08** | Signing & notarization | Dikerjakan di Phase 6; butuh sertifikat/akun Apple Developer & sertifikat Windows. Sampai itu tersedia, artifact bersifat unsigned dev build (diberi label jelas). |
| **D-09** | Bahasa UI | Inggris (sesuai referensi), string terpusat di satu modul. |
| **D-10** | Lisensi proyek | Belum ditentukan; tidak memblokir Phase 1, tetapi harus diputuskan sebelum distribusi publik. |

Jika tidak ada keberatan, default di atas dipakai sebagai baseline implementasi.

---

## 7. Rekomendasi Langkah Berikutnya

1. Setujui (atau koreksi) keputusan **D-01 s.d. D-10**.
2. Setujui dokumen `01-srs.md`, `02-architecture.md`, ADR 0001–0012, roadmap, risk register, dan MVP acceptance criteria.
3. Baru lanjut **Phase 1**: scaffold workspace, skema SQLite + migrasi + test, design tokens, project skeleton yang bisa di-build.
4. Tidak ada kode fitur yang ditulis sebelum persetujuan diberikan.

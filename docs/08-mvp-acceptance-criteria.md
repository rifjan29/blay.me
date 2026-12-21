# 08 — MVP Acceptance Criteria (v0.1.0)

- **Status:** Draft untuk persetujuan
- **Tanggal:** 2026-12-18
- **Definisi MVP:** seluruh requirement MUST/SHOULD Phase 1–4 + release gate Phase 6 (QA lintas platform, benchmark, audit keamanan, packaging). Phase 5 (Docker, developer companion, network diagnostics) **tidak** termasuk MVP.
- **Aturan bukti:** setiap kriteria harus dibuktikan dengan test otomatis atau hasil pengukuran/observasi tertulis (tanggal, OS, perangkat, langkah). Tidak ada klaim "selesai" tanpa implementasi + bukti. Angka mock bukan bukti.

---

## A. Desktop Core & Lifecycle

| ID | Kriteria | Bukti |
|---|---|---|
| AC-CORE-01 | Single instance: launch kedua memunculkan instance yang ada (dashboard/widget); tidak ada dua proses/DB writer. | Manual + integration |
| AC-CORE-02 | Tray muncul di OS target yang didukung dengan menu Open Dashboard, Show/Hide Widget, status screen time, Pause/Resume tracking, Quit. Bila tray tidak tersedia (mis. GNOME tanpa ekstensi), kontrol Quit & window tetap dapat diakses lewat Settings/widget dan keterbatasan terdokumentasi. | Manual GitHub/Mutter/Windows/macOS |
| AC-CORE-03 | Autostart default OFF; menyalakan/mematikan menulis/menghapus entri autostart OS dan bertahan setelah restart. | Manual per OS |
| AC-CORE-04 | Menutup dashboard tidak mematikan aplikasi; Quit melakukan flush akhir dan seluruh proses berhenti ≤ 2 dtk (tidak ada proses/thread zombie). | Manual + test shutdown |
| AC-CORE-05 | Geometri window dipulihkan setelah restart; jika monitor asal tidak ada, window/widget pindah ke monitor utama dan tetap terlihat penuh. | Unit clamp + manual |
| AC-CORE-06 | Minimize/maximize/close native bekerja di dashboard; "Minimize to widget" berfungsi. | Manual 3 OS |
| AC-CORE-07 | Toggle always-on-top widget berlaku langsung dan tersimpan. | Manual (X11/Win/macOS; Wayland dicatat sebagai keterbatasan) |
| AC-CORE-08 | Izin notifikasi ditolak/diizinkan ditangani dengan benar; pengingat in-app tetap bekerja saat notifikasi native tidak tersedia. | Manual 3 OS |
| AC-CORE-09 | Lock/unlock dan suspend/resume menghentikan/melanjutkan tracking sesuai definisi (diuji di OS yang mendukung; gap guard bekerja saat event hilang). | Unit + manual 3 OS |
| AC-CORE-10 | Tiga mode tampilan (Floating, Tray-only, Auto-hide) berfungsi; Tray-only tidak membuat window webview widget; Auto-hide Unsupported → efektif Floating dengan pesan jelas. | Test + manual |
| AC-CORE-11 | Mengubah interval, tracking, mode tampilan berulang (≥ 20×) tidak menciptakan task ganda; jumlah task stabil. | Integration test |

## B. Floating Widget

| ID | Kriteria | Bukti |
|---|---|---|
| AC-WIDGET-01 | Widget compact menampilkan screen time hari ini, CPU %, RAM % (saat lebar cukup), baterai % (atau N/A), tombol Relax/Hide/Expand. | Frontend test + manual |
| AC-WIDGET-02 | Widget dapat di-drag; posisi tersimpan (X11/Win/macOS). Wayland: posisi absolut tidak diklaim, widget tetap dapat di-drag. | Manual matrix |
| AC-WIDGET-03 | Resize (drag kanan + preset Compact/Standard/Wide) dibatasi 320–640 px logis dan tersimpan setelah restart. | Frontend test + manual |
| AC-WIDGET-04 | Opacity 60–100% berlaku dan tersimpan. | Frontend test + manual |
| AC-WIDGET-05 | Hide menuju tray; Show from tray mengembalikan widget. | Manual |
| AC-WIDGET-06 | Klik badan membuka dashboard; drag dan klik tombol tidak membuka dashboard. | Frontend test + manual |
| AC-WIDGET-07 | Selama ≥ 5 menit refresh telemetri, widget tidak pernah fokus/naik ke depan tanpa aksi pengguna (diverifikasi log fokus OS / observasi). | Manual + integration |
| AC-WIDGET-08 | Multi-monitor: pindah monitor lalu restart → muncul di monitor benar; cabut monitor → muncul di monitor tersisa; DPI 100/125/150% tidak memotong widget. | Manual multi-monitor + unit clamp |
| AC-WIDGET-09 | Window widget/dashboard tersembunyi tidak menerima event telemetri dan tidak menjalankan animasi/timer UI (diverifikasi log/hitungan event). | Integration |
| AC-WIDGET-10 | Sensor tidak tersedia tampil "N/A" + alasan (bukan 0%) di widget dan dashboard. | Frontend test + manual desktop tanpa baterai |
| AC-WIDGET-11 | Transparansi gagal (X11 tanpa compositor) → fallback solid tanpa radius; tidak ada kotak hitam. | Manual X11 tanpa compositor |

## C. Theme System

| ID | Kriteria | Bukti |
|---|---|---|
| AC-THEME-01 | Tersedia Dark Glass, Light Glass, Neon Accent (dan opsi System bila D-01 disetujui); berganti tema langsung tanpa restart. | Frontend test + manual |
| AC-THEME-02 | Tema aktif tersimpan di SQLite dan diterapkan sebelum paint pertama setelah restart (tidak ada flash tema salah). | Manual + SQL check |
| AC-THEME-03 | Tidak ada literal warna di `src/` di luar `src/theme/` (scan CI); semua komponen mengikuti tema aktif. | CI test |
| AC-THEME-04 | Settings menampilkan preview setiap tema/surface yang identik dengan hasil terapan. | Manual + screenshot |
| AC-THEME-05 | Semua kombinasi yang diekspos memiliki set token lengkap; test kelengkapan lulus. | Frontend test |
| AC-THEME-06 | Kontras teks utama/sekunder lulus WCAG AA di semua tema (dihitung di test); fokus keyboard terlihat. | Test + manual |
| AC-THEME-07 | `prefers-reduced-motion` menonaktifkan animasi non-esensial. | Frontend test |
| AC-THEME-08 | Bila D-01 disetujui: 9 kombinasi color×surface berfungsi dan tersimpan. | Frontend test |

## D. Monitoring & Data

| ID | Kriteria | Bukti |
|---|---|---|
| AC-MON-01 | CPU %, RAM/swap, storage, baterai, jaringan, proses, uptime menampilkan **data nyata** dari OS di Linux; di Windows/macOS diverifikasi sesuai matriks `06` (yang tidak tersedia = N/A beralasan). | Manual + contract test 3 OS |
| AC-MON-02 | Tidak ada nilai 0% untuk sensor yang gagal/tidak ada; setiap N/A punya alasan yang dapat dilihat. | Test + audit UI |
| AC-MON-03 | Interval default & batas minimum ditegakkan; pengguna dapat mengubah interval dalam rentang; di luar rentang ditolak dengan pesan validasi. | Unit + frontend test |
| AC-MON-04 | Mode latar aktif saat tidak ada UI terlihat: jumlah pemanggilan grup sesuai tabel cadence (network/thermal/proses tidak dipanggil); tidak ada event ke UI tersembunyi. | Integration dengan fake provider + waktu dipercepat |
| AC-MON-05 | Hanya satu scheduler; perubahan setting tidak menduplikasi polling; tidak ada panic saat provider error. | Integration |
| AC-MON-06 | Ring buffer terbatas (ukuran tetap); tidak ada pertumbuhan tak terbatas. | Unit test |
| AC-MON-07 | DB mencatat 1 snapshot agregat per menit (bukan per tick), rollup per jam, statistik harian; ukuran DB setelah 24 jam ≤ 10 MB (tanpa backup) dan pertumbuhan sesuai retensi. | Integration + benchmark 24 jam |
| AC-MON-08 | Retensi menghapus data melewati batas dan mempertahankan data dalam batas; dapat dikonfigurasi. | Integration test |
| AC-DATA-01 | Semua tabel & index yang disyaratkan ada; migrasi fresh, incremental, idempotent, dan rollback saat gagal lulus test. | Integration test |
| AC-DATA-02 | Semua query memakai binding parameter (review kode + test injeksi input). | Review + test |
| AC-DATA-03 | DB korup terdeteksi `quick_check`; file dikarantina, DB baru dibuat, pengguna diberi tahu; aplikasi tidak crash. | Integration test |
| AC-DATA-04 | Disk read-only/penuh: aplikasi tetap berjalan, UI menunjukkan status storage degraded, tidak crash loop. | Integration test |
| AC-DATA-05 | Hapus riwayat (aktivitas/metrik/notifikasi/semua) bekerja dan terverifikasi isi DB; konfirmasi pengguna ada. | Integration + frontend test |
| AC-DATA-06 | Backup manual (SHOULD) menghasilkan file valid yang bisa di-restore; restore memvalidasi `quick_check`. | Integration test |

## E. Digital Wellbeing

| ID | Kriteria | Bukti |
|---|---|---|
| AC-WELL-01 | State machine lulus semua transisi: Active↔Idle, lock/unlock, suspend/resume, tracking OFF/ON, gap waktu; durasi memakai monotonic; idle edge mengurangi waktu idle dari aktif. | Unit test lengkap dengan fake clock |
| AC-WELL-02 | Screen time harian ≠ uptime; hari lokal, tengah malam, DST, dan perubahan timezone tidak menggandakan/menghilangkan waktu. | Unit + integration test |
| AC-WELL-03 | Sesi aktivitas/idle/locked tersimpan dan direkonsiliasi; kehilangan data saat crash ≤ ~60 dtk. | Integration |
| AC-WELL-04 | Idle detection memakai API OS; tidak ada input hook/keylogger; kode & dependency audit membuktikan tidak ada akses perangkat input/screen capture. | Audit kode/dependency |
| AC-WELL-05 | Di sesi tanpa idle API: degraded mode dengan label jelas; pengguna dapat mematikan tracking; tidak ada crash. | Manual Wayland non-GNOME/VM |
| AC-WELL-06 | Focus session Start/Stop hanya menghitung waktu Active dan tersimpan dengan status benar. | Unit + frontend |
| AC-WELL-07 | Break reminder dipicu berdasarkan akumulasi aktif; default 50 menit/5 menit; interval & durasi dapat diatur; Snooze 10 menit (dapat diubah) menunda pengingat; Dismiss mencatat aksi. | Unit + manual |
| AC-WELL-08 | Notifikasi break dapat dimatikan; tidak ada notifikasi berulang setelah dimatikan; `notification_history` mencatat aksi (shown/snoozed/opened_relax/dismissed). | Integration + manual |
| AC-WELL-09 | Tracking OFF benar-benar menghentikan sampling idle dan tidak ada penulisan aktivitas/statistik baru (terverifikasi DB). | Integration test |
| AC-WELL-10 | Timeline per jam dan statistik mingguan ditampilkan dari data nyata (Recharts lazy-loaded di dashboard). | Frontend test + manual |
| AC-WELL-11 | DND: bila OS mendukung, pengingat ditunda; bila tidak, keterbatasan ditampilkan dan tidak ada klaim palsu. | Manual Windows/macOS |

## F. Relax Mode

| ID | Kriteria | Bukti |
|---|---|---|
| AC-RELAX-01 | Window Relax fullscreen dengan ≥ 5 scene prosedural dan HUD lengkap (scene, soundscape, play/pause, volume, timer, exit). | Frontend test + manual |
| AC-RELAX-02 | Audio **tidak** berbunyi otomatis; baru mulai setelah klik Play; tersedia ≥ 4 soundscape prosedural. | Frontend test + manual |
| AC-RELAX-03 | Exit via tombol dan Esc menghentikan semua audio/timer dan menutup window; tidak ada suara tersisa. | Frontend test + manual |
| AC-RELAX-04 | Timer default = durasi break; reset berfungsi; timer tidak drift (timestamp-based); suspend dijeda (bila diimplementasikan) atau perilaku didokumentasikan. | Unit + manual |
| AC-RELAX-05 | Memulai Relax dari pengingat membuat/memperbarui sesi break; exit lebih awal → status interrupted; selesai → completed; `actual_seconds` terisi. | Integration |
| AC-RELAX-06 | Tidak ada aset audio/gambar eksternal atau request jaringan dari Relax Mode. | Audit jaringan/aset |

## G. Recommendations

| ID | Kriteria | Bukti |
|---|---|---|
| AC-REC-01 | Enam rule MVP terimplementasi dan teruji pada nilai batas; input sama → output sama (deterministik). | Unit test tabel |
| AC-REC-02 | Sub-score berbobot (CPU 20, RAM 20, Termal 20, Storage 15, Baterai 15, Wellbeing 10); dimensi Unavailable dikeluarkan dan bobot dinormalisasi; coverage dilaporkan. | Unit test |
| AC-REC-03 | Coverage < 60% atau CPU/RAM/Storage tidak tersedia → "Insufficient data", bukan skor rendah. Semua sensor tidak tersedia → Unavailable. | Unit test + frontend |
| AC-REC-04 | UI menampilkan skor + breakdown (nilai, status, bobot efektif, kontribusi, alasan) + label "Indicative — not a hardware diagnostic". | Frontend test + manual |
| AC-REC-05 | Tidak ada aksi otomatis terhadap proses/sistem; output hanya data/teks. | Audit kode |
| AC-REC-06 | Peringatan Critical yang sama dibatasi 1× per 15 menit. | Unit test |

## H. Security & Privacy

| ID | Kriteria | Bukti |
|---|---|---|
| AC-SEC-01 | Aplikasi berjalan ≥ 30 menit dalam sandbox tanpa jaringan (tray-only, widget, dashboard, Relax) tanpa satu pun upaya koneksi keluar; tidak ada port listen. | Uji sandbox + `lsof`/capture |
| AC-SEC-02 | Tidak ada akun/telemetry/analytics/updater jaringan/crash reporter eksternal di kode atau dependency runtime. | Audit |
| AC-SEC-03 | Capability files hanya mengizinkan event listen/unlisten (+ start-dragging bila diperlukan) untuk window terkait; tidak ada izin fs/shell/http/process. | Review config + audit build |
| AC-SEC-04 | Semua command IPC memvalidasi input (field asing, enum salah, angka di luar batas, key tak dikenal) dan menolak dengan error terstruktur; command memeriksa label window pemanggil. Test mencakup kasus negatif. | Unit/integration IPC validation tests |
| AC-SEC-05 | CSP ketat terpasang; tidak ada `dangerouslySetInnerHTML`, `eval`, inline script, atau sumber eksternal. Nama proses dengan karakter HTML dirender sebagai teks. | Audit + frontend test |
| AC-SEC-06 | Tidak ada eksekusi shell/command, tidak ada helper root/admin, tidak ada elevasi. `cargo audit`/`cargo deny` dan `npm audit` tidak menemukan high/critical tanpa mitigasi. | CI + review |
| AC-SEC-07 | Skema DB tidak memuat judul jendela, URL, isi input, screenshot, command line proses, SSID, atau identifier hardware permanen. Audit privasi tabel/kolom selesai. | Review skema + inspeksi DB |
| AC-SEC-08 | Log lokal tidak memuat data sensitif; rotasi & retensi (7 hari) bekerja; tidak ada pengiriman log. | Review + test |
| AC-SEC-09 | Tidak meminta izin Accessibility, Screen Recording, Input Monitoring, Automation (macOS) / admin (Windows) / root (Linux); tidak ada prompt elevasi. | Manual + audit kode |

## I. Performance & Reliability (diukur, bukan diklaim)

| ID | Metrik | Metode | Gate MVP |
|---|---|---|---|
| AC-PERF-01 | RSS idle widget-only 10 menit (total semua proses aplikasi) | Ukur di hardware referensi low-end; skrip benchmark | **≤ 100 MB** lulus target; 100–130 MB hanya lulus bersyarat dengan optimasi terdokumentasi + waiver tertulis; > 130 MB gagal |
| AC-PERF-02 | RSS tray-only 10 menit | idem | ≤ 80 MB target; gate sama seperti AC-PERF-01 |
| AC-PERF-03 | CPU idle rata-rata 10 menit (widget/tray-only) | Sampling CPU proses | ≤ 1.0% (target ≤ 0.3%); tidak ada lonjakan > 3% berkelanjutan > 5 dtk |
| AC-PERF-04 | Startup sampai tray siap | Timestamp log vs proses start, 10× run | p95 ≤ 2.0 dtk |
| AC-PERF-05 | Dashboard pertama terbuka | Waktu dari klik sampai konten terlihat | ≤ 800 ms setelah window tampil (hardware referensi) |
| AC-PERF-06 | Tulis DB steady-state | Hitung transaksi via log/instrumentasi 10 menit | ≤ 2 transaksi/menit rata-rata |
| AC-PERF-07 | Soak 72 jam (ganti tema, buka/tutup dashboard, sleep/resume) | RSS, jumlah thread, ukuran DB dicatat berkala | Tidak crash; RSS setelah warm-up naik < 10%; jumlah thread stabil; DB sesuai batas retensi |
| AC-PERF-08 | Relax audio 30 menit | RSS/CPU | Tidak ada pertumbuhan memori berkelanjutan; audio bersih saat exit |
| AC-REL-01 | Semua mode error diuji: sensor gagal, DB read-only, file korup, monitor dicabut, tray gagal, audio context gagal | Integration/manual | Tidak crash; pesan jelas; fallback sesuai dokumen |

## J. Cross-Platform

| ID | Kriteria | Bukti |
|---|---|---|
| AC-PORT-01 | Build, lint, dan seluruh test otomatis hijau di CI Linux, Windows, macOS. | CI run (link) |
| AC-PORT-02 | Manual smoke checklist per OS selesai dan ditandatangani: Linux X11 + Wayland (GNOME, KDE bila tersedia) + X11 tanpa compositor; Windows 10/11 (termasuk multi-monitor/DPI); macOS 12+ (Intel/Apple Silicon sesuai ketersediaan). | `tests/manual/results-*.md` |
| AC-PORT-03 | Setiap platform yang belum dapat diuji nyata diberi label jelas (beta/unsupported) dan tidak diklaim terverifikasi. | Release notes |
| AC-PORT-04 | Fitur yang tidak didukung OS tampil N/A/Unavailable dengan alasan; tidak ada crash atau angka palsu. | Manual + contract test |

## K. Aksesibilitas & Kualitas UX

| ID | Kriteria | Bukti |
|---|---|---|
| AC-A11Y-01 | Semua kontrol dapat diakses keyboard; fokus terlihat; widget/toast/Relax memiliki nama aksesibel. | Frontend test (RTL) + manual |
| AC-A11Y-02 | Informasi status tidak hanya bergantung pada warna; kontras AA di semua tema. | Test + manual |
| AC-UX-01 | State loading, empty, error, unavailable, dan insufficient data ditampilkan eksplisit di setiap layar relevan. | Frontend test + manual |
| AC-UX-02 | Bahasa UI Inggris konsisten; string terpusat; tidak ada teks debug/simulator di build produksi. | Review |

## L. Dokumentasi & Packaging

| ID | Kriteria | Bukti |
|---|---|---|
| AC-DOC-01 | README berisi cara build/test/run per OS, prasyarat, lokasi data, cara uninstall, dan known limitations. | Review |
| AC-DOC-02 | `THIRD_PARTY_NOTICES` lengkap; aset prosedural tidak menambah lisensi; tidak ada aset tanpa lisensi jelas. | `cargo deny` + review |
| AC-DOC-03 | Privacy statement singkat: data yang disimpan, yang tidak pernah dikumpulkan, tanpa jaringan. | Review |
| AC-DOC-04 | Laporan benchmark aktual & hasil audit keamanan tersimpan di `docs/reports/`. | File laporan |
| AC-PKG-01 | Artifact dapat diinstal & dijalankan: Linux `.deb` dan AppImage (minimal satu), Windows installer, macOS `.app`/`.dmg`. Signing/notarization bila kredensial tersedia; bila tidak, artifact ditandai unsigned dev build. | Install test di VM bersih |
| AC-PKG-02 | Uninstall tidak meninggalkan autostart; data pengguna di lokasi terdokumentasi dan dapat dihapus. | Manual |

---

## Ringkasan Sign-off MVP

MVP dinyatakan lulus hanya jika:
1. Semua kriteria **MUST** di atas lulus dengan bukti.
2. Tidak ada temuan keamanan high/critical terbuka; tidak ada network egress runtime.
3. Benchmark dilaporkan apa adanya; waiver (bila ada) tertulis dan disetujui.
4. Known limitations per OS terdokumentasi dan terlihat di UI.
5. Daftar penyimpangan (jika ada) dari SRS disetujui; tidak ada fitur Phase 5 yang diklaim sebagai MVP.

**Di luar MVP (tidak dinilai):** Docker monitoring, developer companion, network diagnostics, auto-update, custom theme editor, i18n tambahan, Flatpak/Snap/Mac App Store.

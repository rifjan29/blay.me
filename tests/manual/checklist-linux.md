# Manual Verification Checklist — Linux

- **Status eksekusi:** BELUM DIEKSEKUSI sebagai checklist manual (2026-12-20). Yang sudah berjalan hanya verifikasi otomatis lokal di Linux/GNOME Wayland (lihat `docs/reports/phase-6-linux-readiness.md`).
- **Versi aplikasi:** 0.1.0 (build lokal)
- **Sesi wajib diuji (isi terpisah bila perlu):**
  - [ ] GNOME Wayland (sesi dasar yang tersedia di lingkungan pengembangan)
  - [ ] X11 native (bukan XWayland)
  - [ ] X11 **tanpa** compositing manager (mis. Openbox/i3 tanpa compositor) — verifikasi fallback transparansi
  - [ ] KDE Plasma Wayland (bila tersedia)
- **Template hasil:** salin file ini ke `tests/manual/results-linux-<tanggal>-<sesi>.md` setelah eksekusi dan isi bukti (screenshot/log/perintah).

## Metadata Lingkungan

| Field | Nilai |
|---|---|
| Tanggal / penguji | |
| Distro + kernel (`uname -a`) | |
| Desktop/kompositor (`echo $XDG_SESSION_TYPE $XDG_CURRENT_DESKTOP $WAYLAND_DISPLAY $DISPLAY`) | |
| GPU / driver (`lspci -k` atau `glxinfo -B`) | |
| Jumlah monitor + resolusi + skala (100/125/150%) | |
| Versi Node/Rust/Tauri/WebKitGTK | |
| Mode jalankan (`npm run tauri dev` / binary / package) | |
| Commit/build ID (bila ada) | |

## 0. Prasyarat & Build

- [ ] `npm ci` selesai tanpa error.
- [ ] `npm run check` lulus (typecheck, lint, check:colors, vitest).
- [ ] `npm run build` lulus.
- [ ] `cargo fmt --all -- --check` lulus.
- [ ] `cargo clippy --workspace --all-targets --offline -- -D warnings` lulus.
- [ ] `cargo test --workspace --offline` lulus.
- [ ] `npm audit --omit=dev` melaporkan 0 vulnerability (atau temuan dicatat dengan mitigasi).
- [ ] `npm run tauri dev` (atau binary) berhasil membuka widget/tray tanpa panic di log.

## A. Startup, Lifecycle, Tray & Tampilan

- [ ] **AC-CORE-01** Jalankan instance kedua saat app hidup: tidak ada proses/DB writer kedua; dashboard instance pertama muncul/fokus.
- [ ] **AC-CORE-02** Tray muncul (bila AppIndicator/StatusNotifier tersedia) dengan menu Show Dashboard, Show Widget, Hide Widget, Relax, screen time hari ini, Pause/Resume tracking, Display Mode, Settings…, Quit blay.me.
- [ ] **AC-CORE-02 fallback** Uji sesi tanpa tray (bila memungkinkan): app tetap jalan, capability tray Unavailable, Settings tetap punya Quit dan kontrol mode.
- [ ] **AC-CORE-03** Launch at startup default OFF; aktifkan → cek entri autostart OS dibuat; restart sesi → app otomatis jalan; nonaktifkan → entri dihapus.
- [ ] **AC-CORE-04** Tutup dashboard: app tetap hidup di tray/widget. Quit dari tray/Settings: seluruh proses berhenti ≤ 2 detik, tidak ada proses/thread zombie/port tertinggal; log menunjukkan flush DB berhasil.
- [ ] **AC-CORE-05/06** Pindahkan dashboard/widget, restart → geometri dipulihkan. Cabut/putus monitor asal atau ubah resolusi → window pindah ke monitor tersisa dan terlihat penuh. Minimize/maximize/close native dashboard bekerja; "Minimize to widget" berfungsi.
- [ ] **AC-CORE-07** Toggle always-on-top widget berlaku langsung dan tersimpan setelah restart (catat perilaku Wayland vs X11).
- [ ] **AC-CORE-08** Izin notifikasi: tolak izin → UI tetap menampilkan pengingat in-app/toast dan status izin jujur; izinkan → test notification native muncul. Tidak ada crash.
- [ ] **AC-CORE-09** Lock/unlock dan suspend/resume OS nyata menghentikan/melanjutkan tracking sesuai definisi; cek sesi/segmen di DB setelah resume. Gap guard bekerja saat event hilang.
- [ ] **AC-CORE-10** Tiga mode tampilan: Floating, Tray Only (tidak membuat/menampilkan widget), Auto-Hide. Di Wayland Auto-Hide harus menampilkan pesan Unsupported dan efektif Floating; di X11 uji fullscreen app → widget tersembunyi lalu muncul.
- [ ] **AC-CORE-11** Ubah interval monitoring, tracking, mode tampilan bergantian ≥ 20×; jumlah task/thread stabil (cek log/`ps -L`), tidak ada polling ganda.

## B. Floating Widget

- [ ] **AC-WIDGET-01** Widget compact menampilkan Screen (screen time hari ini / "Paused" saat tracking OFF), CPU %, RAM %, Battery % atau N/A, tombol Relax/Hide/Expand. Pada lebar minimum 320 px, Screen/CPU/RAM/Battery tetap terlihat.
- [ ] **AC-WIDGET-02** Drag widget berfungsi. Di X11 posisi tersimpan setelah restart; di Wayland catat bahwa posisi absolut tidak diklaim (tetap bisa di-drag). Uji batas layar tidak hilang.
- [ ] **AC-WIDGET-03** Resize native tepi kanan (bila didukung WM) dan slider/preset Compact 370 / Standard 475 / Wide 560; batas 320–640 px dipaksa; tersimpan setelah restart. Bila resize native gagal, fallback slider/preset tetap bekerja.
- [ ] **AC-WIDGET-04** Opacity 60–100% berlaku live sebagai CSS opacity root widget (bukan transparansi window OS) dan tersimpan.
- [ ] **AC-WIDGET-05** Hide → widget hilang ke tray; Show dari tray → kembali.
- [ ] **AC-WIDGET-06** Klik badan widget membuka dashboard. Drag/klik tombol (Relax/Hide/Expand/options) tidak membuka dashboard; klik setelah gesture drag tetap diabaikan sampai gesture berikutnya.
- [ ] **AC-WIDGET-07** Biarkan refresh telemetri ≥ 5 menit: widget tidak pernah merebut fokus atau naik ke depan tanpa aksi pengguna (verifikasi log fokus OS/mata).
- [ ] **AC-WIDGET-08** Multi-monitor: pindah widget ke monitor kedua lalu restart → muncul di monitor benar; cabut monitor → muncul di monitor tersisa. Uji DPI 100/125/150% tidak memotong widget.
- [ ] **AC-WIDGET-09** Saat dashboard/widget tersembunyi, tidak ada event telemetri yang diterima/diproses dan animasi/timer UI berhenti (cek log/devtools atau instrumentasi).
- [ ] **AC-WIDGET-10** Di mesin tanpa baterai/sensor: widget menampilkan "N/A" + alasan (bukan 0%).
- [ ] **AC-WIDGET-11** Di X11 tanpa compositor: widget tampil sebagai kartu solid opak bersudut siku (`data-composited="false"`) tanpa radius/kotak hitam; environment note di Settings menyebut compositor tidak ada. Di sesi composited: transparansi bekerja.

## C. Tema & Settings

- [ ] **AC-THEME-01** Dark Glass, Light Glass, Neon Accent, 9 kombinasi `color × surface`, dan System mode berganti tema live tanpa restart.
- [ ] **AC-THEME-02** Tema aktif tersimpan di SQLite; restart → tidak ada flash tema salah sebelum paint pertama (cek `theme-bootstrap.js` + SQLite).
- [ ] **AC-THEME-03/05** Tidak ada literal warna di luar `src/theme/` (test CI); semua kombinasi token lengkap.
- [ ] **AC-THEME-04/06** Preview Settings sesuai hasil terapan; kontras teks AA dan focus ring terlihat di semua tema; `prefers-reduced-motion` menonaktifkan animasi non-esensial.
- [ ] **AC-MON-03** Interval monitoring di luar batas ditolak dengan pesan validasi; nilai valid tersimpan.
- [ ] Semua kontrol Settings dapat diakses keyboard; error gabungan bisa di-dismiss.

## D. Monitoring, Wellbeing & Relax (runtime)

- [ ] **AC-MON-01/02** Overview menampilkan data nyata Linux (CPU, RAM/swap, thermal/fan, GPU, network, storage, battery, system/uptime, top processes); sensor tidak tersedia tampil N/A + alasan, bukan 0%.
- [ ] **AC-WELL-01/02** Screen time harian masuk akal (bukan uptime); uji tengah malam/perubahan TZ bila memungkinkan; cek timeline per jam & statistik mingguan cocok dengan SQLite.
- [ ] **AC-WELL-03** Sesi aktivitas/idle/locked tersimpan; matikan paksa app (kill -9) lalu restart → sesi in-progress direkonsiliasi `interrupted` dan kehilangan data ≤ ~60 dtk.
- [ ] **AC-WELL-04** Tidak ada prompt izin input monitoring/screen recording/aksesibilitas/root; audit proses tidak membuka device input/capture.
- [ ] **AC-WELL-05/11** Uji sesi/GNOME non-Wayland atau matikan D-Bus idle/DND (bila memungkinkan): degraded mode berlabel jelas, tidak crash. DND aktif → pengingat ditunda; bila DND tidak didukung, UI menyatakan keterbatasan.
- [ ] **AC-WELL-06** Focus Start/Stop hanya menghitung waktu Active dan tersimpan status/durasi benar.
- [ ] **AC-WELL-07/08** Break reminder dipicu setelah akumulasi aktif sesuai interval; Snooze menunda; Dismiss mencatat aksi; notifikasi native muncul (jika izin granted) + toast; matikan notifikasi break → tidak ada notifikasi berulang; `notification_history` mencatat shown/snoozed/opened_relax/dismissed; tombol Start Break membuka Relax.
- [ ] **AC-WELL-09** Tracking OFF → sampling idle/DND berhenti dan tidak ada penulisan aktivitas/statistik baru di DB; nyalakan lagi → berlanjut. Check tray Pause/Resume sinkron.
- [ ] **AC-WELL-10** Timeline per jam, weekly stats, target harian tampil dari data nyata.
- [ ] **AC-RELAX-01** Window Relax fullscreen dengan ≥ 5 scene prosedural (Forest/Mountain/Ocean/Rain/Lake) dan HUD lengkap (scene, soundscape, Play/Pause, volume, timer, Exit, Esc hint).
- [ ] **AC-RELAX-02** Audio tidak berbunyi saat window dibuka; baru berbunyi setelah klik Play; ≥ 4 soundscape dapat dipilih; tidak ada aset/request jaringan.
- [ ] **AC-RELAX-03** Exit lewat tombol dan Esc menghentikan semua audio/timer dan menutup window; tidak ada suara tersisa; `relax_session_finish` dipanggil sekali.
- [ ] **AC-RELAX-04** Timer default = durasi break; timestamp-based tanpa drift (bandingkan dengan jam); Reset timer mengembalikan countdown ke durasi planned tanpa menyalakan audio; suspend/window hidden → countdown pause dan lanjut dengan sisa waktu saat kembali.
- [ ] **AC-RELAX-05** Mulai Relax dari reminder membuat/memperbarui sesi break; exit lebih awal → `interrupted`; selesai timer → `completed`; `actual_seconds` terisi benar.
- [ ] **AC-RELAX-06** Audio 30 menit: pantau RSS/CPU stabil, tidak ada pertumbuhan memori berkelanjutan, tidak ada request jaringan, audio bersih saat exit.

## E. Recommendations, Health & Data Controls

- [ ] **AC-REC-01..05** Health summary menampilkan skor/coverage/breakdown + disclaimer "Indicative — not a hardware diagnostic"; kondisi sensor minim → `Insufficient data`/`Unavailable` (bukan skor rendah palsu); kartu insight tidak memiliki tombol aksi otomatis; tidak ada kill/ubah sistem.
- [ ] **AC-REC-06** Critical notification yang sama dibatasi 1× per 15 menit per rule (uji dengan kondisi CPU/RAM tinggi terkendali; cek `notification_history` hanya metadata).
- [ ] **AC-DATA-05** Hapus riwayat metrics, notifications, dan semua: konfirmasi inline wajib; data hilang sesuai cakupan di DB; wellbeing/settings/tema tetap sesuai aturan; UI/tray/health refresh segera.
- [ ] **AC-DATA-06** Backup manual membuat file valid di `backups/`; daftar backup tampil; buat > 7 backup → yang lama dipangkas; restore memvalidasi `quick_check`, reload settings/tema/autostart/window/monitor, menolak backup rusak/tidak lengkap tanpa mengubah data live.
- [ ] **AC-DATA-03** Uji DB korup: hentikan app, rusakkan salinan `blay.db` (mis. timpa byte), jalankan app → file lama dikarantina `blay.db.corrupt-<timestamp>` (beserta wal/shm jika ada, tanpa menimpa karantina lama), DB bersih dibuat, banner recovery tampil dan dapat di-dismiss, app tidak crash.
- [ ] **AC-DATA-04** Uji disk read-only/penuh (mis. mount/chmod direktori data): app tetap jalan dengan storage in-memory degraded, banner degraded tampil, tidak crash loop; data tidak diklaim tersimpan permanen.
- [ ] **AC-MON-07** Ukur ukuran DB setelah pemakaian 24 jam atau simulasi/percepat: ≤ 10 MB tanpa backup dan pertumbuhan sesuai retensi; retensi menghapus data melewati batas dan mempertahankan yang dalam batas.

## F. Keamanan, Privasi & Aksesibilitas

- [ ] **AC-SEC-01** Jalankan mode tray-only, widget, dashboard, dan Relax ≥ 30 menit dalam sandbox/lingkungan tanpa jaringan; tidak ada upaya koneksi keluar dan tidak ada port listening (`ss -tulpn`, `lsof -p <pid>` atau log sandbox).
- [ ] **AC-SEC-02/07/08** Tidak ada akun/telemetry/updater/remote crash reporter; inspeksi `blay.db` tidak memuat judul window, URL, input, command line proses, SSID, hardware ID; log lokal tidak sensitif dan rotasi 7 hari.
- [ ] **AC-SEC-03/04** Capability files hanya event listen/unlisten; input IPC tidak dikenal/di luar batas ditolak error terstruktur; command menolak label window yang tidak berhak.
- [ ] **AC-SEC-05/09** CSP ketat; tidak ada prompt admin/root/aksesibilitas/screen recording; nama proses berkarakter HTML tampil sebagai teks.
- [ ] **AC-A11Y-01/02 / AC-UX-01** Semua kontrol dapat dijangkau keyboard, fokus terlihat, widget/toast/Relax punya nama aksesibel; status tidak hanya warna; loading/empty/error/unavailable/insufficient tampil eksplisit; UI konsisten berbahasa Inggris tanpa teks debug/simulator.
- [ ] **AC-DOC-01/03** README akurat untuk build/test/run, data, uninstall, keterbatasan, dan privacy statement; `THIRD_PARTY_NOTICES.md` sesuai lockfile.

## G. Performance & Soak (isi angka aktual)

Gunakan `tests/benchmarks/measure-linux.sh` saat app berjalan (lihat `--help`).

| Metrik | Metode | Target/gate | Hasil aktual | Lulus/Waiver |
|---|---|---|---|---|
| **AC-PERF-01** RSS idle widget-only 10 menit | `measure-linux.sh --mode widget-only --duration 600` | ≤ 100 MB (100–130 MB waiver) | | |
| **AC-PERF-02** RSS idle tray-only 10 menit | `--mode tray-only --duration 600` | ≤ 80 MB (waiver sama) | | |
| **AC-PERF-03** CPU idle rata-rata 10 menit | idem; catat rata-rata & lonjakan | ≤ 1.0% (target ≤0.3%); tidak >3% >5 dtk | | |
| **AC-PERF-04** Startup sampai tray siap | 10× run; timestamp log vs start proses | p95 ≤ 2.0 dtk | | |
| **AC-PERF-05** Dashboard pertama terbuka | klik → konten terlihat | ≤ 800 ms setelah window tampil | | |
| **AC-PERF-06** Tulis DB steady-state | log/instrumentasi 10 menit | ≤ 2 transaksi/menit rata-rata | | |
| **AC-PERF-07** Soak 72 jam | ganti tema, buka/tutup dashboard, sleep/resume; catat RSS/thread/DB berkala | tidak crash; RSS post-warmup naik <10%; thread stabil; DB sesuai retensi | | |
| **AC-PERF-08** Relax audio 30 menit | `measure-linux.sh --mode relax-audio --duration 1800` | memori stabil; audio bersih saat exit | | |
| **AC-MON-07** Ukuran DB 24 jam | pemakaian/simulasi 24 jam | ≤ 10 MB tanpa backup | | |

## H. Uninstall & Kebersihan Data

- [ ] Matikan Launch at startup → entri autostart OS hilang.
- [ ] Quit app → tidak ada proses tersisa.
- [ ] Hapus `~/.local/share/me.blay.desktop/` (atau lokasi data aktual) → restart app membuat DB baru bersih; tidak ada file karantina/backup tersisa di lokasi lain. (Bila memakai paket OS kelak: uninstall paket tidak menghapus data pengguna — verifikasi dan dokumentasikan.)

## Ringkasan Sign-off

| Bagian | Lulus | Gagal | Waiver/catatan |
|---|---:|---:|---|
| 0. Build & prasyarat | | | |
| A. Startup/lifecycle/tray | | | |
| B. Widget | | | |
| C. Tema & settings | | | |
| D. Monitoring/wellbeing/Relax | | | |
| E. Recommendations/data controls | | | |
| F. Security/privacy/a11y | | | |
| G. Performance/soak | | | |
| H. Uninstall | | | |

- **Kesimpulan:** [ ] Lulus / [ ] Lulus dengan waiver tertulis / [ ] Gagal
- **Daftar waiver (tanggal, alasan, penanggung jawab):**
- **Bukti terlampir (path):**
- **Nama & tanda tangan penguji / tanggal:**

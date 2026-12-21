# 07 — Risk Register & Cross-Platform Risks

- **Status:** Draft untuk persetujuan
- **Tanggal:** 2026-12-18
- **Skala:** Probabilitas (P) & Dampak (D): H = High, M = Medium, L = Low. Rating awal = P×D (H/H = risiko utama).
- **Terkait:** `06-cross-platform-implementation.md`, ADR-0004/0006/0008/0012, `01-srs.md`

---

## 1. Risiko Cross-Platform & Teknis

| ID | Risiko | Platform | P | D | Mitigasi / Fallback | Verifikasi |
|---|---|---|---|---|---|---|
| R-01 | **Wayland tidak mengizinkan client memposisikan window / mengatur always-on-top.** Widget tidak bisa restore posisi absolut; selalu-on-top dapat diabaikan compositor. | Linux Wayland | H | M | Deteksi sesi; jangan klaim fitur; posisi absolut hanya disimpan di X11/Win/macOS; widget tetap bisa di-drag pengguna; ukuran/opacity tetap tersimpan; catatan di Settings & dokumen. | Manual GNOME/KDE Wayland (Phase 2/6) |
| R-02 | **Idle/lock/suspend detection terfragmentasi di Wayland.** GNOME punya Mutter IdleMonitor; KDE/wlroots lain tidak; lock events bergantung logind. | Linux Wayland | H | M | Backend per sesi; degradasi ke lock/awake + label "Idle detection unavailable"; opsi nonaktifkan tracking; gap-time guard; tidak memakai input hook. | Unit test state machine; manual X11 vs GNOME Wayland vs KDE |
| R-03 | **Auto-hide fullscreen tidak tersedia di Wayland**, dan best-effort di macOS/X11 bisa gagal untuk window tertentu. | Semua (utama Linux Wayland) | H | L | Mode Auto-hide = Unsupported → efektif Floating; toggle manual/tray tetap ada; tanpa polling gagal berulang. | Capability `foreground_fullscreen`; manual |
| R-04 | **Transparansi/blur tidak didukung tanpa compositor (X11) atau mahal di WebKitGTK.** Widget bisa tampak kotak hitam atau boros GPU. | Linux (X11 & WebKitGTK) | M | M | Deteksi compositor X11 → fallback solid tanpa radius/blur; pengukuran CPU/GPU dengan glass vs flat; opsi surface Flat/Clay. | Manual X11 tanpa compositor; benchmark |
| R-05 | **Target memori 50–100 MB berisiko terhadap baseline WebView** (WebKitGTK multi-proses, Recharts). | Semua (utama Linux) | H | H | Lazy-create/destroy dashboard & relax; widget bundle tanpa Recharts; event hanya ke window terlihat; matikan animasi tersembunyi; ukur RSS total semua proses; bila >100 MB lakukan optimasi, bila tetap >130 MB minta waiver tertulis (tidak boleh klaim). | Benchmark Phase 2/6 di hardware referensi |
| R-06 | **Sensor suhu/fan/power/disk-health tidak tersedia atau butuh privilege** di Windows/macOS/sebagian Linux. | Semua | H | M | Provider mengembalikan `Unavailable(reason)`; capability UI; tidak ada helper root/driver; tidak ada fallback angka palsu. | Contract test + manual perangkat |
| R-07 | **Battery health/cycle count tidak tersedia di sebagian perangkat** (desktop, Windows cycles, Apple Silicon design capacity). | Semua | M | L | Field nullable; kartu baterai menampilkan N/A untuk sub-metrik; rekomendasi baterai memakai data yang ada. | Unit/contract test; manual laptop |
| R-08 | **Kesalahan hitung screen time**: event lock/suspend terlewat, idle edge, gap waktu, DST/timezone, jam mundur. | Semua | M | H | Monotonic clock untuk durasi; gap guard; sesi berbasis interval; unit test semua transisi, DST, timezone; rekonsiliasi hari lokal; flush ≤ 60 dtk. | Unit + integration test; manual sleep/resume |
| R-09 | **DB korup, disk penuh, atau gagal tulis** menyebabkan crash loop/data hilang. | Semua | L | H | WAL + transaksi; `quick_check` startup + karantina DB korup; error DB → status degraded, UI tetap jalan; backup opsional; batas write; penanganan error tanpa unwrap. | Integration test (read-only dir, corrupt file, disk penuh simulasi) |
| R-10 | **Notifikasi native berbeda**: izin macOS bisa ditolak; toast Windows unpackaged butuh shortcut/AUMID; daemon Linux bisa tidak ada/DND. | Semua | M | M | Fallback toast in-app; status izin/kapabilitas di Settings; installer membuat shortcut; jangan catat "shown" bila tidak terkirim; DND best-effort; manual test tiap OS. | Manual: izin ditolak/diizinkan, DND on/off, Linux daemon |
| R-11 | **Tray tidak muncul** di GNOME tanpa ekstensi AppIndicator / desktop tanpa StatusNotifier. | Linux | M | M | Menu "Quit" dan kontrol window juga tersedia di Settings dashboard; widget tetap jalur interaksi; dokumentasi kebutuhan ekstensi; tidak mengandalkan tray sebagai satu-satunya jalan keluar. | Manual GNOME (dengan/tanpa ekstensi) |
| R-12 | **Signing/notarization/SmartScreen**: tanpa sertifikat, macOS Gatekeeper & Windows SmartScreen memblokir/memperingatkan pengguna. | Windows/macOS | H | M | Anggarkan sertifikat Apple Developer & code signing Windows; Phase 6; artifact unsigned diberi label "dev build" dan tidak diklaim siap publik. | Release checklist Phase 6 |
| R-13 | **Perbedaan WebView**: WebView2 belum terpasang, WebKitGTK versi lama, perilaku Web Audio/backdrop-filter/autoplay berbeda. | Semua | M | M | Baseline OS jelas; installer WebView2 bootstrap; `AudioContext` dibuat pada user gesture; fallback CSS tanpa blur; smoke test di 3 engine. | CI build + manual 3 OS |
| R-14 | **Celah keamanan pada dependensi** atau dependency berbahaya. | Semua | M | H | Minimalkan dependensi; lockfile; `cargo audit`/`cargo deny`/`npm audit`; review setiap dependency baru; CSP & capability ketat; tidak ada skrip eksternal. | CI audit; review |
| R-15 | **Fragmentasi packaging Linux** (distro/WebKitGTK/tray library) dan sandbox Flatpak/Snap membatasi sysfs/D-Bus. | Linux | M | L | Target `.deb` + AppImage untuk Ubuntu/Fedora-like; dokumentasikan dependensi; Flatpak/Snap tidak di MVP. | Install test di VM bersih |
| R-16 | **Multi-monitor & DPI**: posisi/ukuran kacau saat pindah monitor, scaling berbeda, monitor dicabut. | Semua | M | M | Simpan physical + scale + monitor asal; clamp ke area kerja; fallback monitor utama; uji 100/125/150%; hotplug event. | Unit (clamp) + manual multi-monitor |
| R-17 | **Kebocoran memori/task ganda** setelah perubahan setting, buka/tutup window, atau soak panjang. | Semua | M | H | Satu supervisor + CancellationToken; bounded channel & `watch`; window dihancurkan; test jumlah task; soak 72 jam; pause animasi saat hidden. | Integration test + benchmark soak |
| R-18 | **Docker socket setara root** (Phase 5) berisiko menaikkan privilege aplikasi. | Semua | — | H | Post-MVP; ADR keamanan terpisah; opt-in eksplisit; read-only endpoint; tanpa exec/start/stop; tidak ada akses default. | Tidak ada di MVP |
| R-19 | **Data mock referensi terbawa ke produksi** (Docker statis, top apps, insight, toggle simulator) → melanggar aturan proyek. | Semua | L | H | Simulator & Docker dihapus dari produksi; fixture hanya di `tests/`/`src/test/`; lint/CI melarang import fixture di kode produksi; code review. | CI grep + review |
| R-20 | **Dua instance / dua writer** menyebabkan lock DB atau data ganda. | Semua | L | M | Plugin single-instance; DB dibuka sekali oleh writer; busy_timeout; file lock OS. | Integration + manual double-launch |
| R-21 | **API macOS tidak terdokumentasi/berubah** (distributed lock notifications, SMC, IOAccelerator) gagal di versi macOS tertentu. | macOS | M | M | Semua akses best-effort dengan fallback Unavailable; tanpa private entitlement; manual matrix macOS 12+; tidak mengandalkan satu API saja untuk lock (idle + gap guard). | Manual macOS |
| R-22 | **Ekspektasi desain**: referensi hanya prototipe web; native chrome/behavior berbeda (Wayland, tray, window). | Semua | M | L | Dokumen keputusan desain (D-01..D-09); UI fidelity untuk konten, chrome native; komunikasikan limitasi di Settings/dokumen. | Review desain Phase 2 |
| R-23 | **Scope creep** (Docker, Design System, developer companion) menunda MVP. | Semua | M | M | Roadmap gate; Phase 5 terkunci sampai MVP; Design System dev-only; perubahan scope butuh persetujuan. | Review milestone |
| R-24 | **Kepatuhan lisensi** aset/dependency. | Semua | L | M | Aset prosedural; `THIRD_PARTY_NOTICES`; `cargo deny` licenses; tidak menambah aset tanpa lisensi jelas. | CI `cargo deny`; review |
| R-25 | **Residu setelah uninstall** (autostart, data) membingungkan pengguna. | Semua | L | M | Dokumentasi lokasi data & cara uninstall; toggle autostart dihapus saat dimatikan; tidak ada layanan/daemon terpisah. | Manual uninstall test |
| R-26 | **Kontras/aksesibilitas tema** (Light/Neon) tidak memenuhi AA atau informasi hanya lewat warna. | Semua | M | L | Test kontras otomatis per token; label teks/ikon untuk status; review aksesibilitas; focus ring. | Vitest contrast test + manual |

---

## 2. Prasyarat & Kendala Lingkungan Saat Ini

| Item | Status | Dampak |
|---|---|---|
| Rust toolchain (`cargo`, `rustc`) | **Belum terpasang** di mesin kerja | Phase 1/2 tidak bisa dimulai sampai dipasang (rustup + toolchain stable). |
| Dependensi sistem Tauri Linux (WebKitGTK 4.1, build-essential, librsvg, tray libs) | Belum diverifikasi | Perlu instalasi sebelum `tauri dev/build`. |
| Node/npm | Tersedia (Node v22.14.0, npm 10.9.2) | Frontend bisa di-scaffold lebih dulu. |
| Mesin/VM Windows & macOS untuk uji manual | Belum tersedia/diverifikasi | Wajib untuk gate MVP; CI saja tidak cukup untuk sensor, tray, toast, multi-monitor. |
| Sertifikat signing (Apple Developer, Windows) | Belum ada | Tidak memblokir pengembangan; memblokir distribusi publik tanpa peringatan keamanan. |

---

## 3. Architecture Tripwires (kapan desain harus ditinjau ulang)

1. Jika RSS idle widget-only **> 130 MB** setelah optimasi lazy window/chunking → evaluasi ulang arsitektur window atau opsi framework; jangan mengklaim target tercapai.
2. Jika WebKitGTK tidak mendukung `backdrop-filter`/transparansi secara memadai di distro target → default surface Linux ke Flat/Clay atau solid, dengan catatan.
3. Jika idle detection Wayland tidak dapat diandalkan di GNOME/KDE → perlu keputusan produk apakah tracking di Wayland dianggap "approximate (active while unlocked)" dengan label jelas, atau hanya fitur manual (focus/break) tanpa auto-idle.
4. Jika Windows toast untuk build terinstal terbukti tidak andal → evaluasi plugin notifikasi alternatif atau tray balloon, dengan uji nyata.
5. Jika jumlah crate/abstraksi memperlambat pengiriman → gabungkan crate yang tidak punya batas bermakna (tetap menjaga aturan OS hanya di `blay-platform`).
6. Jika Docker (Phase 5) tidak dapat diamankan dengan read-only API yang memadai → batalkan/tunda fitur daripada memberi akses socket root ke aplikasi.

Setiap perubahan desain fundamental harus dijelaskan dan disetujui terlebih dahulu, lalu dicatat sebagai ADR baru.

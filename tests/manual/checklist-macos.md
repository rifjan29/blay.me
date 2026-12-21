# Manual Verification Checklist — macOS

- **Status eksekusi:** BELUM DIEKSEKUSI (2026-12-20). Aplikasi belum pernah di-build atau dijalankan di macOS (Intel/Apple Silicon) nyata maupun CI remote. Checklist ini adalah gate Phase 6 sebelum rilis diklaim mendukung macOS.
- **Target:** macOS 12+ (uji Intel x64 dan Apple Silicon arm64 sesuai ketersediaan), Xcode Command Line Tools, Node.js 22+, Rust stable (rustfmt + clippy).
- **Ekspektasi implementasi saat ini (jujur):** provider `sysinfo` bersama melayani CPU/RAM/storage/network/processes/uptime; **battery, thermal, GPU, foreground fullscreen, dan monitor wellbeing/idle/lock/DND di macOS masih mengembalikan `Unsupported`/`NotImplementedOnOs`**. UI harus menampilkan N/A + alasan / mode degraded dan tidak crash atau menampilkan angka 0 palsu. Notifikasi native, tray/menu bar, autostart LaunchAgent, window, dan bundling `.app`/`.dmg` belum diverifikasi.
- **Privasi macOS:** aplikasi **tidak boleh** meminta izin Accessibility, Screen Recording, Input Monitoring, atau Automation, dan tidak boleh memicu prompt admin/elevasi. Checklist ini memverifikasi tidak adanya prompt tersebut.
- **Template hasil:** salin ke `tests/manual/results-macos-<tanggal>-<mesin>.md` setelah eksekusi.

## Metadata Lingkungan

| Field | Nilai |
|---|---|
| Tanggal / penguji | |
| Versi macOS + arsitektur (`sw_vers`, `uname -m`) | |
| Model/hardware (Intel/Apple Silicon) | |
| Jumlah monitor + skala (Retina/non-Retina) | |
| Versi Node/Rust/Tauri/Xcode CLT | |
| Mode jalankan (`npm run tauri dev` / `.app` / `.dmg`) | |
| Build/commit ID + status signing/notarization | |

## 0. Build & Prasyarat

- [ ] `xcode-select --install` terpenuhi; `npm ci` lulus.
- [ ] `npm run check` lulus (typecheck, lint, check:colors, vitest).
- [ ] `npm run build` lulus.
- [ ] `npm audit --omit=dev` bersih atau temuan tercatat.
- [ ] `cargo fmt --all -- --check` lulus.
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` lulus.
- [ ] `cargo test --workspace` lulus tanpa `--offline`.
- [ ] `npm run tauri dev` (atau `.app`) berhasil membuka menu bar/tray + widget; tidak ada panic di log/Console.
- [ ] Bila bundle dibuat: catat apakah `.app`/`.dmg` **unsigned dev build**; verifikasi Gatekeeper/notarization sesuai kredensial (atau catat belum tersedia).

## A. Desktop Core, Menu Bar, Tampilan & Startup

- [ ] **AC-CORE-01** Instance kedua tidak membuat proses/DB writer kedua; dashboard instance pertama muncul.
- [ ] **AC-CORE-02** Status item/menu bar muncul dengan menu lengkap (Show Dashboard, Show Widget, Hide Widget, Relax, screen time, Pause/Resume tracking, Display Mode, Settings…, Quit).
- [ ] **AC-CORE-03** Autostart default OFF; aktifkan → LaunchAgent/Login Items dibuat dan bertahan setelah logout/login; nonaktifkan → entri hilang.
- [ ] **AC-CORE-04** Tutup dashboard tidak mematikan app; Quit melakukan flush dan seluruh proses berhenti ≤ 2 detik; tidak ada proses zombie/port listen.
- [ ] **AC-CORE-05/06** Geometri dipulihkan setelah restart; cabut/ubah monitor → window pindah ke monitor tersisa; traffic light minimize/maximize/close native dan "Minimize to widget" bekerja.
- [ ] **AC-CORE-07** Always-on-top widget berlaku langsung dan tersimpan.
- [ ] **AC-CORE-08** Izin notifikasi macOS: tolak/izinkan ditangani; saat ditolak pengingat in-app/toast tetap bekerja; tombol test notification mencerminkan capability.
- [ ] **AC-CORE-09** Sleep/wake dan lock/unlock macOS menghentikan/melanjutkan tracking sesuai definisi (catat mode degraded wellbeing non-Linux).
- [ ] **AC-CORE-10** Floating, Tray Only, Auto-Hide berfungsi; bila fullscreen detect Unsupported, UI menyatakan jujur dan efektif Floating.
- [ ] **AC-CORE-11** Ubah interval/tracking/mode ≥ 20× → jumlah task/thread stabil, tidak ada polling ganda.

## B. Floating Widget

- [ ] **AC-WIDGET-01** Widget menampilkan Screen (screen time atau Paused), CPU, RAM, Battery (N/A + alasan "not implemented on this OS" bila stub), Disk/Net saat lebar cukup, tombol Relax/Hide/Expand.
- [ ] **AC-WIDGET-02** Drag widget; posisi tersimpan setelah restart; multi-monitor clamp benar.
- [ ] **AC-WIDGET-03** Resize native tepi kanan (bila didukung) + slider/preset 320–640 px; nilai tersimpan setelah restart.
- [ ] **AC-WIDGET-04** Opacity 60–100% berlaku sebagai CSS opacity root dan tersimpan.
- [ ] **AC-WIDGET-05/06** Hide/Show via tray; klik badan membuka dashboard, drag/tombol tidak.
- [ ] **AC-WIDGET-07** Observasi ≥ 5 menit refresh telemetri: widget tidak merebut fokus/naik ke depan.
- [ ] **AC-WIDGET-08** Multi-monitor + Retina/non-Retina: widget tidak terpotong; pindah monitor lalu restart → muncul di monitor benar.
- [ ] **AC-WIDGET-09** Window tersembunyi tidak menerima/memproses event telemetri & timer UI berhenti (cek log/devtools).
- [ ] **AC-WIDGET-10** Sensor tidak tersedia tampil N/A + alasan, bukan 0%.
- [ ] **AC-WIDGET-11** Transparansi widget WKWebView: catat perilaku; fallback solid tetap terbaca tanpa kotak hitam.

## C. Tema, Settings, Monitoring & Data

- [ ] **AC-THEME-01..08** Semua tema/kombinasi + System mode live tanpa restart; tersimpan setelah restart tanpa flash; preview sesuai; kontras & focus ring; reduced-motion menonaktifkan animasi non-esensial.
- [ ] **AC-MON-01/02** Data nyata CPU/RAM/storage/network/processes/uptime dari macOS; sensor stub tampil N/A + alasan; tidak ada angka 0 palsu.
- [ ] **AC-MON-03..06** Validasi interval; background cadence; tidak ada task ganda; ring buffer terbatas; event hanya ke window terlihat.
- [ ] **AC-DATA-03/04** Uji DB korup (karantina + DB baru + banner); uji folder data read-only/penuh (degraded in-memory + banner, tidak crash).
- [ ] **AC-DATA-05** Hapus riwayat metrics/notifications/all dengan konfirmasi; cek DB dan refresh UI/tray/health.
- [ ] **AC-DATA-06** Backup manual, pruning 7 terbaru, restore tervalidasi + reload settings/tema/autostart/window; tolak backup rusak tanpa mengubah data live.
- [ ] **AC-DOC-02/03 / AC-PERF** Cek lokasi data `~/Library/Application Support/me.blay.desktop/`, log rotasi, ukuran DB; catat RSS/CPU/startup (Activity Monitor atau instrumentasi setara).

## D. Wellbeing, Relax & Recommendations (mode degraded yang jujur)

- [ ] **AC-WELL-05** Wellbeing pada macOS menampilkan status degraded/Unavailable yang jelas (monitor native belum diimplementasikan); app tetap berjalan; pengguna dapat mematikan tracking; tidak ada crash.
- [ ] **AC-WELL-06** Focus Start/Stop; **AC-WELL-07/08** break reminder berbasis akumulasi aktif, snooze/dismiss, notifikasi native/toast, disable notifikasi; riwayat notifikasi.
- [ ] **AC-WELL-09** Tracking OFF menghentikan sampling/penulisan aktivitas.
- [ ] **AC-WELL-10** Timeline & statistik mingguan tampil; **AC-WELL-11** DND/Focus macOS: tampilkan keterbatasan bila tidak didukung, jangan klaim palsu.
- [ ] **AC-RELAX-01..06** Relax fullscreen, 5 scene, 4 soundscape, audio tidak autoplay, Play/Pause/volume, timer timestamp + reset, pause suspend/visibility, Esc/tombol exit, sesi break completed/interrupted + actual_seconds, 30 menit audio stabil, tanpa request jaringan.
- [ ] **AC-REC-01..06** Health summary/breakdown/disclaimer; Insufficient/Unavailable benar; tidak ada aksi otomatis; Critical cooldown 15 menit per rule; notifikasi Critical native atau catat gap.

## E. Keamanan, Privasi, Aksesibilitas & Uninstall

- [ ] **AC-SEC-01** Jalankan ≥ 30 menit di lingkungan tanpa jaringan/sandbox (tray-only/widget/dashboard/Relax); tidak ada koneksi keluar/port listen (`lsof -nP -i -a -p <pid>` atau Little Snitch/Wireshark).
- [ ] **AC-SEC-02/07/08** Inspect DB: tidak ada judul window/URL/input/cmdline/SSID/hardware ID; log lokal tidak sensitif, retensi 7 hari; tidak ada akun/telemetry.
- [ ] **AC-SEC-03..05/09** Capability hanya event listen/unlisten; IPC input invalid ditolak; CSP ketat; **tidak ada prompt Accessibility/Screen Recording/Input Monitoring/Automation/admin**; nama proses ber-HTML dirender teks.
- [ ] **AC-A11Y/UX** Keyboard/focus/nama aksesibel; status tidak hanya warna; loading/empty/error/unavailable eksplisit; UI Inggris konsisten tanpa teks debug.
- [ ] **AC-PKG/Uninstall** Bila `.app`/`.dmg` tersedia: drag ke Applications, jalankan, lalu hapus; cek LaunchAgent/autostart dibersihkan (matikan Launch at startup sebelum hapus atau hapus plist manual); hapus `~/Library/Application Support/me.blay.desktop/` → restart membuat data baru bersih. Catat status signing/notarization.

## Ringkasan Sign-off

| Bagian | Lulus | Gagal | Waiver/catatan |
|---|---:|---:|---|
| 0. Build & prasyarat | | | |
| A. Startup/lifecycle/tray | | | |
| B. Widget | | | |
| C. Tema/settings/monitoring/data | | | |
| D. Wellbeing/Relax/health | | | |
| E. Security/privacy/a11y/uninstall | | | |

- **Kesimpulan:** [ ] Lulus / [ ] Lulus dengan waiver / [ ] Gagal
- **Daftar waiver / fitur yang ditandai beta/unsupported di OS ini:**
- **Bukti terlampir (path):**
- **Nama & tanda tangan penguji / tanggal:**

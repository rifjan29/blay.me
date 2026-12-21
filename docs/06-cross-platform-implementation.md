# 06 — Implementasi Lintas Platform: Perbedaan OS, Izin, dan Fallback

- **Status:** Draft untuk persetujuan; catatan implementasi Phase 3 diperbarui 2026-12-20
- **Tanggal:** 2026-12-18 (revisi status 2026-12-20)
- **Terkait:** SRS MON/WELL/CORE/WIDGET, ADR-0004, ADR-0006, ADR-0008; `07-risks.md`

> **Status implementasi (2026-12-20):** Phase 2 dan Phase 3 baru memverifikasi Linux (GNOME Wayland) secara lokal. Linux memakai `sysinfo` + probe sysfs (`power_supply`, `hwmon`, `drm`), X11 EWMH fullscreen, serta monitor wellbeing native: idle X11 MIT-SCREEN-SAVER / GNOME Wayland Mutter IdleMonitor (D-Bus), lock/unlock GNOME ScreenSaver & logind D-Bus, suspend/resume logind `PrepareForSleep`, DND best-effort GNOME. X11 native belum diuji manual. Windows/macOS saat ini hanya memakai `SysinfoProbe` bersama (CPU/RAM/storage/network/proses/uptime); battery/thermal/GPU/foreground serta seluruh monitor wellbeing non-Linux mengembalikan `Unavailable(NotImplementedOnOs)`/`Unsupported*` (mode degraded), dan build/launch di kedua OS belum diverifikasi. Tabel di bawah adalah target desain; bukti dan gap ada di `reports/phase-2-verification.md` dan `reports/phase-3-verification.md`.

Dokumen ini mendokumentasikan **bagaimana tiap OS diimplementasikan**, **apa yang tersedia**, **izin apa yang dibutuhkan**, dan **fallback apa yang terjadi bila tidak tersedia**. Tanda: ✅ native/andal · ◐ best-effort/parsial (harus diverifikasi) · ✖ tidak tersedia di MVP (dikembalikan sebagai `Unavailable`, bukan angka palsu). Semua tanda harus dikonfirmasi di Phase 2/3/6; tabel ini target desain, bukan klaim hasil uji.

---

## 1. Baseline & Deteksi Lingkungan

| Platform | Baseline MVP | Catatan |
|---|---|---|
| Linux | Ubuntu 22.04+ x64 (distro lain dengan WebKitGTK 4.1 + tray setara) | X11 dan Wayland (GNOME/KDE) diuji; Wayland memiliki keterbatasan window & idle. |
| Windows | Windows 10/11 x64 | Butuh WebView2 Runtime (sudah ada di sebagian besar Win10/11; installer menyertakan bootstrap). |
| macOS | macOS 12+ (arm64 & x64) | Distribusi Developer ID (bukan Mac App Store). |

**Deteksi sesi Linux:** baca `XDG_SESSION_TYPE`, `WAYLAND_DISPLAY`, `DISPLAY`, `XDG_CURRENT_DESKTOP`. Kunci keputusan:
- `wayland` (walau `DISPLAY` ada karena XWayland) → aturan **Wayland**: posisi window/always-on-top/fullscreen-foreground tidak dapat diandalkan; X11 API hanya untuk XWayland client, tidak melihat jendela native Wayland.
- `x11` → X11 API tersedia (XScreenSaver, EWMH, compositor selection).
- Tidak diketahui → coba X11 (jika `DISPLAY`), lalu fallback Unavailable.

**Capability probe** dijalankan saat startup dan saat environment berubah; hasilnya `Vec<Capability>` yang dikirim ke UI (Settings → System capabilities).

---

## 2. Matriks Ketersediaan per Kemampuan

### 2.1 Metrik sistem

| Kemampuan | Linux | Windows | macOS | Fallback bila tidak tersedia |
|---|---|---|---|---|
| CPU usage % | ✅ `/proc/stat` (via sysinfo) | ✅ Win32 (sysinfo) | ✅ mach/sysctl (sysinfo) | — (wajib ada; gagal → `ReadFailed`) |
| CPU frequency | ◐ cpufreq sysfs / `/proc/cpuinfo` | ◐ API daya prosesor | ◐ sering ✖ di Apple Silicon | `Unavailable(NoHardware/NotImplementedOnOs)` |
| RAM used/total | ✅ `/proc/meminfo` | ✅ GlobalMemoryStatusEx (sysinfo) | ✅ sysctl/sysinfo | — |
| Swap used/total | ✅ `/proc/swaps` | ✅ Win32 (sysinfo) | ✅ sysctl (sysinfo) | `0` hanya jika OS benar-benar melaporkan 0 |
| ZRAM | ◐ deteksi `/sys/block/zram*`/`/proc/swaps` | ✖ (tidak ada konsep) | ✖ | `Unavailable(NotImplementedOnOs)` |
| GPU usage/temp | ◐ DRM sysfs (`gpu_busy_percent` untuk AMD/Intel tertentu), hwmon; NVML opsional | ◐ PDH counter/NVML best-effort | ◐ IOKit `IOAccelerator` best-effort | `Unavailable(NoHardware/OS)` + tidak tampil sebagai 0 |
| Suhu (CPU/package) | ◐/✅ `hwmon` `temp*_input` (tergantung driver & izin) | ◐/✖ biasanya butuh admin/WMI | ◐ SMC best-effort; sering butuh privilege → ✖ | `Unavailable(PermissionDenied/NoHardware)` |
| Fan RPM | ◐ `hwmon` `fan*_input` | ◐/✖ butuh vendor driver/EC | ◐ SMC (izin) | `Unavailable` |
| Storage usage | ✅ statvfs/sysinfo per volume | ✅ Win32 (sysinfo) | ✅ statfs/sysinfo | — |
| Disk health (SMART) | ✖ butuh root/ioctl | ✖ butuh admin | ✖ butuh root | `Unavailable(PermissionDenied)` |
| Battery % & charging | ✅ `/sys/class/power_supply` (fallback UPower D-Bus optional) | ✅ `GetSystemPowerStatus` + IOCTL baterai | ✅ IOKit IOPS (via `starship-battery`) | Desktop tanpa baterai → `Unavailable(NoHardware)` |
| Battery health % | ◐ `energy_full`/`energy_full_design` (bila ada) | ◐ full-charged vs design capacity | ◐ kapasitas via IOKit (sering parsial di Apple Silicon) | `Unavailable` |
| Battery cycles | ◐ `cycle_count` | ◐ sering ✖ | ✅/◐ IOKit `CycleCount` | `Unavailable` |
| Power draw | ◐ RAPL (`energy_uj`, sering root-only) / `power_now` | ◐ battery rate (mW) | ◐ IOKit battery | `Unavailable(PermissionDenied/NoHardware)` |
| Network interfaces & throughput | ✅ `/proc/net/dev` + delta/elapsed | ✅ IP Helper/sysinfo | ✅ getifaddrs/sysinfo | `Unavailable` bila tidak ada interface |
| Active processes (nama, CPU, RAM) | ✅ `/proc` (sysinfo) | ✅ Win32 (sysinfo) | ✅ sysctl (sysinfo) | 🛈 proses milik user lain bisa terbatas; daftar top-N saja |
| Uptime | ✅ `/proc/uptime` | ✅ `GetTickCount64` | ✅ `kern.boottime` | — |

Catatan kejujuran data: **null/Unavailable ≠ 0**. Kolom DB nullable; UI menampilkan `N/A`. Hanya swap 0 yang dilaporkan OS sebagai 0 yang dianggap nilai nyata.

### 2.2 Wellbeing & sesi

| Kemampuan | Linux | Windows | macOS |
|---|---|---|---|
| Idle detection | ✅ X11 (XScreenSaver); ◐ GNOME Wayland (Mutter IdleMonitor D-Bus); ✖ Wayland lain (mis. KDE/wlroots di MVP) | ✅ `GetLastInputInfo` | ✅ `CGEventSourceSecondsSinceLastEventType` |
| Lock/unlock events | ◐ logind D-Bus (`Lock`/`Unlock`, `LockedHint`) | ✅ WTS session notifications | ◐ distributed notification `com.apple.screenIsLocked/Unlocked` + CGSession dictionary |
| Suspend/resume events | ◐ logind `PrepareForSleep` | ✅ `WM_POWERBROADCAST` | ✅ NSWorkspace willSleep/didWake |
| Foreground fullscreen (auto-hide) | ◐ X11 EWMH (`_NET_WM_STATE_FULLSCREEN`); ✖ Wayland | ✅ foreground window rect vs monitor rect | ◐ CGWindowList/NSWorkspace (best-effort; tanpa Screen Recording) |
| DND / Focus detection | ◐ hanya jika API desktop tersedia (mis. inhibitor/portal); umumnya ✖ | ✅ `SHQueryUserNotificationState` (Quiet Time/Presentation/Busy) | ✖ (tidak ada API publik yang sesuai) |

**Degraded mode:** bila idle tidak tersedia → tracking memakai lock/awake saja; UI menandai "Idle detection unavailable"; pengguna dapat mematikan tracking. Tidak ada input hook.

### 2.3 Window, tampilan, dan integrasi OS

| Kemampuan | Linux | Windows | macOS |
|---|---|---|---|
| Transparansi & rounded window | ◐ butuh compositor; X11 tanpa compositor → solid fallback | ✅ DWM | ✅ |
| `backdrop-filter` (glass) | ◐ WebKitGTK; bisa berat/tidak didukung → fallback tanpa blur | ✅ WebView2 | ✅ WKWebView |
| Always-on-top | ◐ X11 ✅; Wayland tergantung compositor | ✅ | ✅ |
| Posisi window absolut (widget) | ✅ X11; ✖ Wayland (compositor yang menentukan) | ✅ | ✅ |
| Multi-monitor & DPI | ◐ X11 + Wayland (posisi tidak bisa di-set di Wayland) | ✅ PerMonitorV2 | ✅ |
| Skip taskbar widget | ◐ tergantung WM/EWMH | ✅ `WS_EX_TOOLWINDOW`/skip | ✅ accessory/policy |
| Tray icon | ◐ butuh AppIndicator/StatusNotifier; GNOME perlu ekstensi | ✅ | ✅ menu bar |
| Native notification | ◐ notification daemon (D-Bus); tergantung desktop | ◐ WinRT toast (butuh shortcut/AUMID saat terinstal) | ✅ UNUserNotificationCenter (butuh izin) |
| Autostart | ✅ XDG autostart `.desktop` | ✅ Registry Run (HKCU) | ✅ LaunchAgent |
| Fullscreen (Relax) | ✅ (WM) | ✅ | ✅ |

### 2.4 Status implementasi Phase 3 (per 2026-12-20)

| Kemampuan | Status lokal Linux (GNOME Wayland) | Status Windows/macOS |
|---|---|---|
| Idle detection | Terimplementasi: X11 XScreenSaver query; Wayland GNOME `org.gnome.Mutter.IdleMonitor.GetIdletime` lewat D-Bus; wayland non-GNOME → `Unavailable(NotSupported)` | `UnsupportedIdle` → `Unavailable(NotImplementedOnOs)`; engine degraded memakai lock/awake |
| Lock/unlock | Terimplementasi: sinyal GNOME ScreenSaver D-Bus dan logind session `Lock`/`Unlock` + `LockedHint`; jika D-Bus tidak ada → `Unavailable` | `UnsupportedSession` (tanpa event); gap-time guard tetap aktif |
| Suspend/resume | Terimplementasi: logind `Manager.PrepareForSleep`; gap > 2×tick+margin tidak dikreditkan sebagai active; Relax timer pause saat `asleep` | `UnsupportedSession`; gap-time guard tetap melindungi |
| DND | Best-effort GNOME (inhibitor/portal bila terdeteksi); umumnya `Unavailable` | `UnsupportedDnd` → `Unavailable` |
| Notifikasi + toast | Notifikasi native via plugin Tauri (notification daemon D-Bus) + `app:toast` hanya bila `main` terlihat; riwayat `shown` dicatat hanya saat benar-benar terkirim | Belum diverifikasi; status tidak dapat dipaksakan |
| Relax Mode | Window fullscreen, 5 scene SVG prosedural, 4 soundscape WebAudio opt-in, timer timestamp, pause on suspend, pencatatan `break_sessions`/`completed`/`interrupted`/`skipped` | Kode frontend sama; fullscreen/audio/notifikasi belum diuji |

Catatan kejujuran: verifikasi Phase 3 dijalankan lewat unit/integration/component test dan build lokal di Linux; tidak ada bukti manual X11 native, Windows, maupun macOS. Detail di `reports/phase-3-verification.md`.

---

## 3. Detail Implementasi per OS

### 3.1 Linux (`LinuxProvider`)

**Sumber data**
- `/proc` & `/sys` melalui `sysinfo` untuk CPU, memori, swap, disk, jaringan, proses, uptime. `sysinfo` di-refresh selektif per grup; jangan `refresh_all()` tiap tick.
- CPU frequency: `/sys/devices/system/cpu/cpu*/cpufreq/scaling_cur_freq` (kHz) atau `cpuinfo_cur_freq`; fallback `/proc/cpuinfo` `cpu MHz`. Bila tidak ada (VM/ARM) → `Unavailable`.
- Baterai: parsing `/sys/class/power_supply/*` (`type=Battery`): `capacity`, `status`, `energy_full`/`charge_full`, `energy_full_design`/`charge_full_design`, `cycle_count`, `power_now`/`current_now`×`voltage_now`. Gunakan `starship-battery` atau parser sysfs sendiri di adapter. Bila direktori kosong → `NoHardware`. UPower D-Bus (`org.freedesktop.UPower`) boleh dipakai sebagai fallback bila sysfs tidak terbaca, dengan capability terpisah.
- Thermal/fan: `/sys/class/hwmon/hwmon*/name`, `temp*_input` (milli-°C), `fan*_input` (RPM). Pilih sensor CPU/package bila label tersedia; jika tidak, laporkan sensor dengan nama chip. Error `EACCES` → `PermissionDenied`.
- GPU: `/sys/class/drm/card*/device/gpu_busy_percent` (bila ada) dan sensor hwmon GPU; bukan jaminan untuk semua driver. NVML (libnvidia-ml) optional di Phase berikut; bila tidak ada library → `Unavailable`.
- Power draw: `power_now` baterai (µW) dan/atau RAPL `/sys/class/powercap/intel-rapl:*/energy_uj` (delta/interval). Bila `EACCES` → `PermissionDenied`.
- ZRAM: deteksi `/sys/block/zram*` atau entri `zram` di `/proc/swaps`; tampilkan sebagai bagian swap/informasi.
- Storage: volume fisik ter-mount (root dan home minimal); hindari pseudo-FS (proc/sysfs/tmpfs bila tidak relevan). SMART: tidak di MVP.

**Wellbeing**
- Idle X11: ekstensi XScreenSaver `XScreenSaverQueryInfo` via `x11rb`/`xcb` → `idle` ms. Bila ekstensi tidak ada → `Unavailable`.
- Idle Wayland GNOME: D-Bus session bus `org.gnome.Mutter.IdleMonitor` object `/org/gnome/Mutter/IdleMonitor/Core`, method `GetIdletime` → ms. Cek nama well-known ada di bus; bila tidak (KDE/sway) → `Unavailable`. (Dukungan wlroots `ext-idle-notify-v1` dipertimbangkan kemudian; bukan MVP.)
- Lock/suspend: system D-Bus `org.freedesktop.login1`: `Manager.PrepareForSleep(bool)` signal untuk suspend/resume; `Session` object milik PID sendiri (via `Manager.GetSessionByPID`) untuk `Lock`/`Unlock` signal dan properti `LockedHint`. Bila logind tidak tersedia (container/session aneh) → lock/suspend events `Unavailable`; gap-time guard tetap melindungi.
- Fullscreen: X11 EWMH: `_NET_ACTIVE_WINDOW` → properti `_NET_WM_STATE` mengandung `_NET_WM_STATE_FULLSCREEN`; abaikan window milik sendiri. Wayland → `Unavailable`.
- DND: tidak ada API universal; bila desktop menyediakan portal/DBus yang terdeteksi dapat ditambahkan, default `Unavailable`.

**Window & desktop**
- Deteksi compositor X11: selection owner `_NET_WM_CM_S<screen>`; tidak ada → matikan transparansi/rounded (pakai permukaan solid). Wayland selalu composited.
- Wayland: jangan mencoba `set_position` untuk restore atau `set_always_on_top` berulang (diabaikan). Widget dapat di-drag pengguna via native drag; UI Settings menampilkan catatan keterbatasan.
- Tray: memakai tray Tauri; di GNOME butuh ekstensi AppIndicator/KStatusNotifierItem. Mitigasi bila tray tidak terlihat: akses "Quit" tersedia di Settings dashboard, dan widget tetap menjadi jalur interaksi; aplikasi tidak boleh terjebak tanpa jalan keluar.
- Notifikasi: notification daemon sesi (D-Bus); tidak ada prompt izin standar.

**Packaging & dependensi runtime:** WebKitGTK 4.1 (`libwebkit2gtk-4.1-0`), GTK3, `libayatana-appindicator3` (atau alternatif yang dipakai tray-icon), `librsvg2-common` (ikon tray), OpenSSL/rustls sesuai stack Tauri. Target paket: `.deb`, AppImage, (`.rpm` bila feasible). Flatpak/Snap tidak di MVP (sandbox membatasi akses sysfs/D-Bus/idle — lihat risk).

### 3.2 Windows (`WindowsProvider`)

**Sumber data**
- `sysinfo` (Win32) untuk CPU, memori, swap/pagefile, disk, jaringan, proses, uptime; CPU frequency best-effort via `CallNtPowerInformation`.
- Baterai: `GetSystemPowerStatus` untuk persen/charging/AC; detail (capacity/health/rate) via `DeviceIoControl` battery IOCTL (`IOCTL_BATTERY_QUERY_INFORMATION`, `IOCTL_BATTERY_QUERY_STATUS`) — dapat memakai `starship-battery` di adapter. Desktop → `NoHardware`.
- Suhu/fan: tidak ada API Win32 generik tanpa admin/vendor driver. `MSAcpi_ThermalZoneTemperature` (WMI) sering butuh admin & tidak universal → pada MVP dilaporkan `Unavailable` kecuali sumber non-privileged terbukti. Tidak memakai LibreHardwareMonitor/driver kernel.
- GPU: best-effort via PDH "GPU Engine" counters (agregasi beberapa instance) dan/atau NVML; bila implementasi tidak stabil untuk MVP → `Unavailable` secara jujur. Tidak memakai WMI berat tiap tick.
- Power draw: battery rate (mW) via IOCTL saat ada baterai; tanpa baterai → `Unavailable`.
- SMART/disk health: WMI `MSStorageDriver_FailurePredictStatus` biasanya butuh admin → `Unavailable` di MVP.
- Proses: `sysinfo` (nama, CPU, memori; tanpa command line).

**Wellbeing & sesi**
- Idle: `GetLastInputInfo` (user32) — `GetTickCount() - lastInputTick`; tangani wrap 32-bit (~49,7 hari) dengan `GetTickCount64`/perhitungan modulo; tidak perlu izin.
- Lock/unlock: `WTSRegisterSessionNotification` pada hidden message-only window (dimiliki thread platform) → `WTS_SESSION_LOCK`/`WTS_SESSION_UNLOCK`; query status awal via `WTSQuerySessionInformation`/`WTSSessionInfoEx` atau `GetLastInputInfo` + desktop switch detection.
- Suspend/resume: `WM_POWERBROADCAST` (`PBT_APMSUSPEND`, `PBT_APMRESUMEAUTOMATIC/RESUME`) pada hidden window yang sama; gap-time guard sebagai jaring pengaman.
- Fullscreen: `GetForegroundWindow` → `GetWindowRect` vs `GetMonitorInfo(MonitorFromWindow)`; abaikan shell/desktop (`Progman`, `WorkerW`, `Shell_TrayWnd`) dan window milik aplikasi; `DwmGetWindowAttribute(DWMWA_CLOAKED)` untuk melewati window tersembunyi. Tanpa izin khusus.
- DND: `SHQueryUserNotificationState` → `QUNS_QUIET_TIME`, `QUNS_PRESENTATION_MODE`, `QUNS_BUSY` (best-effort).

**Window & integrasi**
- Transparansi/always-on-top/skip taskbar didukung Tauri/tao (DWM); `WS_EX_TOOLWINDOW` untuk skip taskbar; hint `WS_EX_NOACTIVATE` hanya dipertimbangkan untuk widget bila klik tetap berfungsi (ADR-0006).
- Notifikasi: plugin notifikasi Tauri (WinRT toast). Toast untuk aplikasi unpackaged membutuhkan shortcut Start Menu dengan AUMID; installer NSIS/MSI membuatnya. Bila toast tidak tampil (dev/unsigned build), fallback toast in-app + tray; status izin tidak dapat dipaksakan. Verifikasi di Phase 3.
- Autostart: Registry `HKCU\...\Run` via plugin resmi (tanpa admin).
- DPI: PerMonitorV2; posisi window dipetakan physical↔logical dengan `scale_factor` monitor asal.

**Packaging:** NSIS `.exe` dan/atau MSI; WebView2 bootstrapper (fixed/runtime); code signing (Authenticode) untuk menghindari SmartScreen (D-08). Tanpa admin saat runtime.

### 3.3 macOS (`MacOSProvider`)

**Sumber data**
- `sysinfo` (mach/sysctl) untuk CPU, memori, swap, disk, jaringan, proses, uptime. CPU frequency sering tidak tersedia di Apple Silicon → `Unavailable`.
- Baterai: `IOPSCopyPowerSourcesInfo`/`IOPSGetPowerSourceDescription` (level, charging, AC) dan `IOServiceGetMatchingServices` (`AppleSmartBattery`) untuk capacity/cycle via `starship-battery` atau IOKit FFI di adapter. Field yang tidak tersedia di Apple Silicon (mis. design capacity) → `health: Unavailable`.
- Suhu/fan: AppleSMC key (mis. `TC0P`, `F0Ac`) melalui IOKit `AppleSMC`. Pada Apple Silicon akses SMC user client dibatasi/butuh root → `Unavailable(PermissionDenied/NotSupported)`; tidak meminta root, tidak memasang helper.
- GPU: best-effort IOKit `IOAccelerator` `PerformanceStatistics`; bila tidak stabil → `Unavailable`.
- Power draw: IOKit battery amperage/voltage best-effort.
- SMART: butuh root → `Unavailable`.
- Proses: sysinfo; proses user lain bisa terbatas; hanya top-N nama/CPU/mem.

**Wellbeing & sesi**
- Idle: `CGEventSourceSecondsSinceLastEventType(kCGEventSourceStateCombinedSessionState, kCGAnyInputEventType)` (CoreGraphics). Tidak memerlukan Accessibility/Input Monitoring karena bukan event tap. Wajib diverifikasi di Phase 3 pada macOS 12–15.
- Suspend/resume: `NSWorkspaceWillSleepNotification` / `NSWorkspaceDidWakeNotification` (serta screens sleep) via `objc2`/`objc` + `NSNotificationCenter` atau `NSWorkspace` notification center.
- Lock/unlock: distributed notification `com.apple.screenIsLocked` / `com.apple.screenIsUnlocked` (best-effort; bukan API publik) dan/atau `CGSessionCopyCurrentDictionary` (`kCGSSessionOnConsoleKey`, `kCGSSessionScreenIsLocked`). Bila tidak terdeteksi → gap-time guard & idle.
- Fullscreen: `NSWorkspace.shared.frontmostApplication` + `CGWindowListCopyWindowInfo` (bounds window terdepan) dibanding frame `NSScreen`; pada macOS 10.15+ nama window butuh Screen Recording, tetapi owner/bounds biasanya tersedia tanpa izin. Bila bounds tidak tersedia → `Unavailable`; **tidak pernah meminta Screen Recording/Accessibility**.
- DND/Focus: tidak ada API publik yang dapat diandalkan → `Unavailable`; UI menjelaskan.

**Window & integrasi**
- Transparansi, always-on-top, multi-monitor/Retina didukung (NSWindow/tao).
- Izin notifikasi: `UNUserNotificationCenter` prompt saat pertama; bila ditolak → hanya toast in-app + status di Settings. Tidak ada cara memaksa; arahkan pengguna ke System Settings.
- Autostart: LaunchAgent (`tauri-plugin-autostart`) atau `SMAppService`; tanpa admin.
- Bila aplikasi tidak punya Dock icon saat widget-only? Kebijakan aktivasi (regular/accessory) ditangani saat window/tray; diverifikasi Phase 2 agar dashboard tetap bisa difokuskan.

**Packaging:** `.app` + `.dmg`; arsitektur `aarch64-apple-darwin` dan `x86_64-apple-darwin` (atau universal); codesign Developer ID + hardened runtime; notarization + staple (butuh akun Apple Developer, D-08). Tidak menargetkan Mac App Store (sandbox membatasi sensor/proses).

---

## 4. Izin & Prompt Pengguna (Ringkasan)

| Platform | Yang mungkin diminta | Yang **tidak** diminta |
|---|---|---|
| Linux | Tidak ada prompt sistem standar; akses file sysfs/procfs & D-Bus sesuai kebijakan distro/desktop | root/sudo, polkit elevation, input device access, screen capture portal |
| Windows | Tidak ada prompt admin; toast bisa dipengaruhi Focus Assist/DND | Administrator/UAC, debug privilege, input hook, screen capture |
| macOS | Notifikasi (prompt sistem saat pertama dipakai); akses folder tidak diminta | Accessibility, Screen Recording, Input Monitoring, Automation, Full Disk Access, root |

Bila izin notifikasi ditolak: fitur pengingat tetap berjalan sebagai toast in-app saat dashboard/widget terlihat, dan Settings menampilkan cara mengaktifkan izin. Jika tidak ada UI terlihat, pengingat tidak dapat ditampilkan — dicatat di `notification_history` sebagai `shown` hanya bila benar-benar dikirim ke OS.

---

## 5. Lokasi Data & Log

| Platform | App data (`me.blay.desktop`) | Log | Backup |
|---|---|---|---|
| Linux | `~/.local/share/me.blay.desktop/` (`XDG_DATA_HOME`) | `~/.local/share/me.blay.desktop/logs/` | `.../backups/` |
| Windows | `%APPDATA%\me.blay.desktop\` | `%APPDATA%\me.blay.desktop\logs\` | `...\backups\` |
| macOS | `~/Library/Application Support/me.blay.desktop/` | `.../logs/` | `.../backups/` |

Path final mengikuti `app_data_dir()` Tauri; tidak ada data di lokasi lain. Uninstall manual menghapus direktori ini (didokumentasikan di README).

---

## 6. Strategi Pengujian Lintas Platform

- **CI matrix** (Linux/Windows/macOS): build, unit test, provider contract test (status `Unavailable` valid untuk sensor yang tidak ada di runner), frontend test, audit.
- **Manual checklist per OS** (`tests/manual/`): sesi X11, GNOME Wayland, KDE (bila tersedia), X11 tanpa compositor; Windows 10/11 dengan 1 & 2 monitor + scaling 100/125/150%; macOS Intel/Apple Silicon dengan notifikasi diizinkan & ditolak.
- **Skenario wajib:** sleep/resume saat aktif; lock/unlock; idle melewati ambang; pindah monitor saat widget berjalan; monitor dicabut; baterai penuh/low; ganti tema; buka/tutup dashboard cepat; keluar saat sesi break berjalan; 72 jam soak.
- **Yang tidak dapat diotomasi** diakui: sensor hardware nyata, toast macOS/Windows, DND, multi-monitor. Hasil manual dicatat dengan tanggal, OS, dan versi.

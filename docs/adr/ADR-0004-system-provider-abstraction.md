# ADR-0004 — `SystemProvider` Abstraction & Capability Honesty

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS MON-01..12, MON-16, REL-01..02, PORT-01..02; `06-cross-platform-implementation.md`

## Context

Setiap OS menyediakan API dan sensor yang berbeda: Linux punya `/proc`, `/sys`, hwmon, power_supply, X11/Wayland; Windows punya Win32/WMI/Performance Counters/Power API; macOS punya IOKit/sysctl/NSWorkspace. Sebagian sensor tidak tersedia di perangkat tertentu (desktop tanpa baterai, VM tanpa sensor suhu, Windows tanpa fan sensor). Membuat API palsu/fallback angka nol akan menyesatkan pengguna dan melanggar aturan proyek.

## Decision

1. **Port di `blay-core`:**
   - `SystemProvider` dengan method per grup, mengembalikan tipe domain ber-`SensorValue<T>`:
     `cpu()`, `memory()`, `network()`, `storage()`, `battery()`, `thermal()`, `gpu()`, `processes(limit)`, `system_info()`.
   - `IdleDetector::idle_duration() -> SensorValue<Duration>`.
   - `SessionMonitor` (stream/event lock, unlock, suspend, resume) dan query status awal.
   - `ForegroundMonitor` (`fullscreen_active() -> SensorValue<bool>`; `Unsupported` bila tidak tersedia).
   - `Clock` (monotonic + wall clock) untuk testabilitas.
2. **Satu provider per OS** dipilih saat kompilasi: `LinuxProvider`, `WindowsProvider`, `MacOSProvider`. Di dalam Linux, provider memilih backend sesi runtime (`X11` / `Wayland-GNOME` / `Wayland-other`) untuk idle, fullscreen, dan lock events.
3. **Tidak ada `unwrap` untuk pembacaan OS.** Kegagalan → `Unavailable { reason, detail }`. `detail` singkat, tidak memuat data sensitif.
4. **Capability probe** dijalankan saat startup dan saat perubahan sesi (mis. login Wayland/X11): `Vec<Capability>` dengan `Available`/`Unavailable(reason)`. UI menampilkannya di Settings.
5. **Tidak ada helper root/admin di MVP.** Sensor yang membutuhkan privilege (mis. SMART, sebagian suhu/fan di Windows/macOS) dilaporkan `PermissionDenied`/`NotSupported` dan tidak diaktifkan. Tidak ada eksekusi `smartctl`, `sensors`, `powershell`, `wmic`, dsb. — semua pembacaan dilakukan lewat API/library dalam proses (kecuali API OS yang memang berbasis D-Bus seperti login1/UPower/Mutter, yang tetap IPC OS, bukan shell).
6. **Library boleh dipakai di dalam adapter**, misalnya `sysinfo` untuk CPU/RAM/jaringan/disk/proses, `starship-battery` (atau pembacaan `power_supply` langsung) untuk baterai — tetapi **abstraksi dan kontrak tetap milik `blay-core`**, sehingga library dapat diganti tanpa menyentuh engine. GPU, hwmon, D-Bus, IOKit, Win32 ditangani adapter khusus.
7. **Default ketika ragu:** `Unavailable(NotImplementedOnOs)` lebih baik daripada data yang tidak akurat. Setiap peningkatan dukungan sensor harus disertai test/verifikasi nyata.
8. **Kontrak pengujian:** setiap provider wajib lulus "provider contract test" (nilai dalam rentang wajar, unit benar, unavailable tidak berbentuk 0, tidak panic, tidak blocking > timeout). Test berbasis OS nyata dijalankan di CI matrix; unit test engine memakai fake provider.

## Ringkasan dukungan yang ditargetkan

| Kemampuan | Linux | Windows | macOS |
|---|---|---|---|
| CPU, RAM/swap, network, disk usage, proses, uptime | sysinfo + `/proc` | sysinfo (Win32) | sysinfo (mach/sysctl) |
| CPU frequency | best-effort cpufreq/sysfs | best-effort power API | sering Unavailable (Apple Silicon) |
| Baterai %/charging | `power_supply` (fallback UPower D-Bus) | Win32 power API/`starship-battery` | IOKit `IOPS` via `starship-battery` |
| Battery health / cycles | sysfs `energy_full*`, `cycle_count` bila ada | desain vs full capacity; cycles sering N/A | IOKit capacity & cycle count |
| Suhu / fan | hwmon (`temp*_input`, `fan*_input`) | sering Unavailable (WMI butuh admin) | SMC best-effort (sering butuh privilege) |
| GPU | DRM sysfs (AMD/Intel), NVML opsional | best-effort/Unavailable di MVP | best-effort/Unavailable di MVP |
| Disk health (SMART) | Unavailable tanpa privilege | Unavailable tanpa admin | Unavailable tanpa privilege |
| Power draw | RAPL/power_supply bila readable | battery rate | battery/IOKit bila tersedia |
| Idle detection | X11 XScreenSaver; GNOME Wayland IdleMonitor; lainnya Unavailable | `GetLastInputInfo` | `CGEventSourceSecondsSinceLastEventType` |
| Lock/suspend | logind D-Bus | WTS + WM_POWERBROADCAST | NSWorkspace notifications |
| Fullscreen foreground | X11 EWMH; Wayland Unavailable | Win32 foreground rect vs monitor | NSWorkspace/CGWindow best-effort |

Detail implementasi, izin, dan fallback ada di `06-cross-platform-implementation.md`; tabel di atas adalah target yang harus diverifikasi, bukan klaim siap.

## Consequences

**Positif**
- Engine/UI tidak perlu tahu OS; perilaku unavailable konsisten.
- Jujur ke pengguna & mudah diaudit (setiap N/A punya alasan).
- Sensor/platform baru dapat ditambah tanpa mengubah domain.

**Negatif / risiko**
- Perbedaan kualitas data antar OS nyata (mis. suhu/fan di Windows/macOS sering N/A) → ekspektasi pengguna harus dikelola lewat UI capability.
- Lebih banyak kode adapter daripada memanggil `sysinfo` langsung; sebagian pembacaan OS harus ditulis manual (hwmon, D-Bus, IOKit).
- Menjaga kontrak provider tetap stabil saat library berubah butuh test disiplin.

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| `sysinfo` langsung di engine | Tidak mencakup baterai/idle/lock/fan/GPU; mencampur domain dengan library; tidak konsisten antar OS. |
| Memanggil `sensors`, `smartctl`, `systemctl`, PowerShell | Eksekusi shell (attack surface, locale/parsing rapuh, butuh privilege, tidak portabel). |
| Satu provider fallback dengan nilai dummy 0 | Melanggar aturan "tidak ada angka palsu", menyesatkan pengguna. |
| Sensor daemon/helper root | Di luar MVP; menambah risiko keamanan & packaging. |

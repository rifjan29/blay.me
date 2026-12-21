# ADR-0008 — Wellbeing State Machine & Native Idle Detection

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS WELL-01..15, SEC-06, REL-01..04; `06-cross-platform-implementation.md`

## Context

Screen time tidak boleh disamakan dengan uptime. Pengguna bisa meninggalkan laptop menyala berjam-jam tanpa input, atau mengunci layar/menutupnya (sleep). Aplikasi harus mengukur waktu aktif secara akurat tanpa melakukan surveillance: tanpa hook keyboard/mouse, tanpa screenshot, tanpa membaca isi layar/aplikasi. API idle dan lock/suspend sangat berbeda antar OS; Wayland membatasi akses global.

## Decision

1. **Definisi aktif:** `Active` = sesi tidak terkunci **dan** perangkat tidak suspend **dan** idle OS < ambang (default 60 dtk, dapat diatur 30–600 dtk).
2. **Sumber deteksi:**
   - Idle: API idle native OS (Linux X11 XScreenSaver; Linux GNOME Wayland `org.gnome.Mutter.IdleMonitor`; Windows `GetLastInputInfo`; macOS `CGEventSourceSecondsSinceLastEventType`). Tidak ada input hook.
   - Lock/suspend: event monitor OS (Linux logind D-Bus `Lock`/`Unlock`/`PrepareForSleep`; Windows WTS session change + power broadcast; macOS NSWorkspace sleep/wake + session notifications) + query status awal.
   - Tidak ada permission khusus untuk idle di Windows/macOS/X11 (best effort); macOS **tidak** meminta Accessibility/Screen Recording. Di Wayland non-GNOME, idle sering tidak tersedia → `Unavailable`.
3. **State machine** (lihat diagram `02`): `Initializing → Active / Idle / Locked / Asleep / Paused`. Transisi valid ditentukan di `blay-wellbeing::state_machine` sebagai fungsi murni (event, waktu, state → state, aksi) sehingga dapat diuji lengkap dengan fake clock.
4. **Durasi memakai monotonic clock** (`Instant`); wall clock hanya untuk timestamp/bucket hari. Tick wellbeing default 5 dtk (dapat 1–10 dtk), terpisah dari scheduler sensor. Gap > `2 × tick + margin` (mis. > 12 dtk) dianggap suspend/clock jump → tidak dikreditkan sebagai aktif.
5. **Idle edge:** saat idle terdeteksi, segmen aktif ditutup pada waktu `now - idle_sec` (bukan `now`), sehingga idle tidak terhitung sebagai aktif. Saat input kembali (idle < ambang), segmen aktif baru dibuka.
6. **Persistensi:** segmen `activity_sessions(state, started_at, ended_at, duration_s, day_key)` ditulis saat segmen ditutup; segmen aktif yang masih berjalan di-flush minimal tiap 60 dtk (partial flush) agar crash kehilangan maksimal ~60 dtk. `daily_statistics` di-update dari segmen (active/idle/locked seconds).
7. **Hari lokal:** bucket `day_key` dihitung saat flush berdasarkan zona waktu lokal; perubahan timezone/DST tidak mengubah durasi monotonic. Hari baru dimulai pada tengah malam lokal. `daily_statistics` merekonsiliasi segmen lintas tengah malam.
8. **Degraded mode:** bila idle API tidak tersedia, engine tetap memakai lock/awake tetapi UI menandai "Idle detection unavailable"; settings menyediakan opsi mematikan tracking. Tidak ada fallback ke hook input.
9. **Opt-out total:** setting `tracking.activity_enabled=false` → state `Paused`, tidak ada polling idle, tidak ada penulisan sesi/statistik aktivitas, timer break dihentikan. Data lama tetap sampai pengguna menghapus lewat "Delete history". Status terlihat di tray.
10. **Focus session:** dimulai/dihentikan pengguna; akumulasi hanya pada state `Active`; disimpan di `focus_sessions(status, active_seconds)`. Tidak mencegah lock/sleep.
11. **Break reminder:** jadwal berbasis akumulasi aktif sejak reset (default 50 menit aktif); saat tercapai → catat `notification_history(shown)` → notifikasi native + toast. Aksi: Start Break/Relax (membuka `break_sessions(kind=break)`), Snooze (default 10 menit), Dismiss. Durasi break default 5 menit. Jika DND terdeteksi dan didukung, pengingat ditunda sampai DND berakhir. Notifikasi dapat dimatikan.
12. **Break/Relax selesai:** actual duration dihitung monotonic; status `completed` jika mendekati planned (≥ 90%) atau `interrupted`/`skipped`; exit lebih awal tetap tercatat. Timer Relax berbasis timestamp (tidak drift).
13. **Tidak ada aksi sistem:** tidak ada force lock, sleep, mute, atau perubahan setting OS.

## Consequences

**Positif**
- Definisi screen time jelas & berbeda dari uptime; perilaku idle/lock/sleep dapat diuji deterministik.
- Tidak ada data input yang dibaca/disimpan → risiko privasi rendah.
- Kehilangan data saat crash dibatasi; pagar performa jelas.

**Negatif / risiko**
- Pengalaman berbeda antar sesi Linux: Wayland non-GNOME mungkin tanpa idle detection & lock events →label jelas di UI.
- Event lock/suspend bisa terlewat (mis. D-Bus tidak tersedia) → deteksi gap waktu menjadi jaring pengaman, dengan kemungkinan overcount maksimal satu tick + margin.
- Perubahan zona waktu/DST saat sesi berjalan menambah kompleksitas rollup (diuji).
- Notifikasi DND di Linux/Windows tidak seragam; fitur ditandai best-effort.

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| Hook keyboard/mouse global (rdev/hook) | Melanggar privasi keamanan (keylogger-like), butuh izin khusus, antivirus/OS memblokir. |
| Menghitung uptime sebagai screen time | Salah secara konsep; melanggar requirement. |
| Menebak idle dari proses/CPU | Tidak akurat, bukan indikator input pengguna, bisa disalahartikan surveillance. |
| Heartbeat frontend (requestAnimationFrame) | Berhenti saat window hidden, tidak mewakili aktivitas pengguna. |
| Menyimpan sampel per detik di DB | Boros; interval flush 60 dtk sudah cukup. |

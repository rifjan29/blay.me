# ADR-0006 — Multi-Window Model, Widget Behaviour, dan Fallback Wayland

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS CORE-01..11, WIDGET-01..11; referensi UI (widget fixed overlay); `06-cross-platform-implementation.md`

## Context

Referensi UI menampilkan widget sebagai elemen `position: fixed` di dalam satu viewport, dan dashboard sebagai panel yang di-switch. Di aplikasi nyata, widget harus berada di atas desktop/aplikasi lain, dapat dipindah/di-resize, tidak merebut fokus saat update, dan tetap berjalan saat dashboard ditutup. Tauri memungkinkan beberapa window native, tetapi perilaku window sangat bergantung platform — khususnya Wayland (tidak ada window positioning/always-on-top universal) dan X11 tanpa compositor (transparansi tidak didukung).

## Decision

1. **Tiga window logis + tray:**
   - `widget` — frameless, transparan, skip taskbar, always-on-top (default ON, bisa dimatikan), dibuat saat startup hanya bila mode membutuhkan widget (bukan Tray-only).
   - `main` (dashboard) — dekorasi native OS; dibuat *lazy* saat pertama dibuka dan **dihancurkan** saat ditutup (state diturunkan ulang dari Rust saat dibuka lagi). Tidak ada state UI yang hanya hidup di window sehingga aman dihancurkan.
   - `relax` — dibuat saat pengguna memulai Relax, fullscreen, dihancurkan saat exit.
   - Tray selalu ada; menu: Open Dashboard, Show/Hide Widget, status ringkas, Pause/Resume tracking, Quit.
2. **Native window chrome untuk dashboard/relax** (minimize/maximize/close native). Custom titlebar ditunda; mengurangi risiko perilaku drag/snap/DPI lintas OS. Tombol "Minimize to widget" tersedia di UI dashboard sebagai aksi eksplisit.
3. **Visibilitas widget = himpunan alasan:** `hidden_reasons ∈ {tray_only, manual, fullscreen, dashboard_or_relax_open}`. Widget tampil jika himpunan kosong. Semua perubahan melewati `WindowManager` tunggal di Rust.
4. **Tidak merebut fokus saat refresh:** update telemetri tidak pernah memanggil `set_focus`/`show`/`set_always_on_top` berulang. Widget hanya menerima klik pengguna biasa. Pada Windows, hint non-activating (`WS_EX_NOACTIVATE`) hanya dipakai jika terbukti tidak mengganggu klik expand; keputusan akhir berdasarkan uji manual Phase 2. Widget tidak muncul di taskbar.
5. **Persistensi geometri:** posisi/ukuran disimpan dalam koordinat physical + scale factor + monitor asal (window dashboard: size/pos; widget: pos/width/opacity/ukuran preset).
   - Validasi saat restore: cari monitor asal; jika tidak ada, pindah ke monitor utama dan clamp ke area kerja; jika monitor ada tetapi window di luar batas, clamp.
   - DPI berubah (pindah monitor): koordinat dinormalisasi ulang dalam logical pixel sebelum clamp.
6. **Drag & resize widget:** drag native window (`start_dragging`) atau window position mengikuti pointer; perbedaan klik vs drag ditentukan ambang gerakan 4 px. Resize lewat handle tepi kanan → command `widget_set_geometry` dengan batas 320–640 logical px. Perubahan disimpan dengan debounce ≤ 500 ms.
7. **Opacity** (60–100%) diterapkan pada konten widget (bukan seluruh window agar teks/ikon tetap konsisten); dipersist.
8. **Mode tampilan:** Floating widget, Tray-only, Auto-hide (lihat state diagram `02`). Tray-only tidak membuat window widget sama sekali (jejak memori terkecil).
9. **Auto-hide fullscreen** memakai `ForegroundMonitor`; polling 2–3 dtk hanya saat mode Auto-hide aktif. Jika `Unsupported`, mode efektif tetap Floating dan UI menjelaskan keterbatasan; tidak melakukan polling gagal berulang.
10. **Fallback platform eksplisit:**
    - **Wayland:** tidak ada API client untuk memposisikan window → posisi absolut widget tidak dapat di-restore; always-on-top bisa diabaikan compositor. Widget tetap dapat di-drag pengguna dan ukuran/opacity tetap tersimpan. Settings menampilkan catatan "Wayland session: position restore & always-on-top may be controlled by your compositor". Tidak ada klaim palsu bahwa posisi tersimpan.
    - **X11 tanpa compositor:** transparansi/rounded corner tidak didukung → window memakai latar solid (token `windowBg` tanpa alpha) dan radius 0; dideteksi dari keberadaan compositing manager (`_NET_WM_CM_S0` atau `x11rb`/`xcb` selection) atau gagal membuat transparent window.
    - **Fullscreen foreground:** hanya tersedia di X11 (EWMH), Windows (foreground window rect vs monitor), macOS (best-effort, tanpa izin Screen Recording). Wayland → Unsupported.
11. **Widget gagal dibuat** (mis. permission/session aneh): aplikasi tetap berjalan dalam Tray-only dan menampilkan notifikasi/penjelasan; tidak crash.

## Consequences

**Positif**
- Memori lebih rendah saat dashboard/relax tidak dipakai (window dihancurkan).
- Perilaku fokus dan multi-monitor dapat diuji sebagai logika murni (himpunan alasan, clamp) + sedikit uji manual.
- Native chrome mengurangi bug platform.

**Negatif / risiko**
- Membuat/menghancurkan window menambah latensi saat membuka dashboard/relax pertama kali (target < 800 ms, diukur).
- Pada Wayland, pengalaman widget lebih terbatas; harus dikomunikasikan jujur di UI/dokumentasi.
- Menguji multi-monitor/DPI membutuhkan lingkungan nyata (VM dengan 2 monitor virtual atau hardware).
- Deteksi compositor X11 menambah kode platform-specific.

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| Satu window yang berubah bentuk (widget ↔ dashboard) | Mengubah dekorasi/ukuran/transparansi saat runtime rapuh di banyak WM; fokus & taskbar berubah tak terduga; wayland resize/position tetap bermasalah. |
| Overlay fullscreen transparan ala referensi | Menutupi seluruh layar, menghalangi input aplikasi lain, butuh overlay/click-through permission, buruk di multi-monitor. |
| Custom titlebar untuk dashboard | Menambah risiko drag/snap/close lintas OS tanpa nilai MVP. |
| Selalu membuat semua window saat startup | Boros memori (khususnya WebKitGTK), bertentangan dengan target resource. |
| Memakai plugin window-state generik tanpa validasi | Tidak menangani monitor hilang/DPI/monitor asal secara memadai; validasi kustom tetap diperlukan. |

# ADR-0010 — Relax Mode: Procedural Scenes & Web Audio

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS RELAX-01..07, SEC-01, A11Y-03; referensi `RelaxModeOverlay`, `RelaxLandscapeSVG`, `AmbientAudioEngine`

## Context

Relax Mode membutuhkan background alam dan audio (lo-fi, hujan, ombak, angin). Opsi umum: aset gambar/audio pihak ketiga (lisensi & ukuran), streaming (butuh jaringan, melanggar local-first), atau prosedural (kode yang menghasilkan visual/audio di perangkat). Referensi sudah menunjukkan pendekatan prosedural: 5 scene SVG gradien dan `AmbientAudioEngine` (noise pink/brown untuk hujan/ombak/angin, chord triangle untuk lo-fi). Ini menghilangkan pertanyaan lisensi dan jaringan. Namun engine referensi memakai `setInterval` tanpa lifecycle cleanup yang lengkap, dan timer `setInterval` rentan drift/suspend.

## Decision

1. **Visual:** scene alam dihasilkan secara prosedural sebagai SVG + gradien (forest, mountain, ocean, rain, lake). Tidak ada foto/aset eksternal; tidak ada request jaringan. Animasi gerakan dibatasi (mis. efek bernapas/ombak halus) dan dinonaktifkan saat `prefers-reduced-motion` atau window tidak terlihat.
2. **Audio:** `AmbientAudioEngine` berbasis Web Audio API dengan 4 pilihan: **Lo-fi Chord Drone**, **Forest Rain**, **Ocean Waves**, **Lake Breeze**.
   - Hujan = noise pink + bandpass; ombak/angin = noise brown/pink + lowpass + LFO; lo-fi = chord progression triangle+lowpass dengan envelope.
   - Semua node dilacak; `stop()` menghentikan source/oscillator, memutus koneksi, dan membersihkan interval/jadwal; `dispose()` dipanggil saat window relax ditutup.
   - AudioContext dibuat saat pertama kali diperlukan (user gesture), di-`resume()` hanya saat play.
3. **Tanpa autoplay:** default paused. Audio hanya mulai setelah klik eksplisit "Play Audio"; mengganti soundscape saat paused tidak memutar apa pun. `aria-pressed`/label jelas.
4. **Kontrol:** play/pause, pilihan soundscape, volume 0–1 (persisted sebagai setting), pilihan scene, timer countdown (default = durasi break; dapat di-reset), exit (tombol + `Escape`).
5. **Timer** dihitung dari timestamp target (`end_at = now + duration`) dengan tick tampilan 1 dtk, bukan akumulasi `setInterval`; saat suspend/`visibilitychange` timer direkonsiliasi dari wall clock; jika window relax ditutup, sesi selesai/diinterupsi. (Pada suspend, perilaku yang dipilih: timer dijeda — waktu suspend tidak dihitung — dengan menyimpan `remaining_at_suspend` lewat event session monitor; detail diimplementasikan di Phase 3.)
6. **Sesi:** `relax_session_start(source, planned_seconds?)` membuat/menautkan `break_sessions`; saat exit, actual duration dihitung monotonic dan status diperbarui (`completed`/`interrupted`). Jika dimulai dari pengingat, sesi break yang sama diperbarui.
7. **Window:** dibuat lazily, fullscreen native, dihancurkan saat exit; tidak ada proses audio di background setelah exit.
8. **Lisensi:** seluruh visual & audio dihasilkan dari kode proyek (tanpa lisensi pihak ketiga). Library pihak ketiga (React, Recharts, Lucide, Tauri, dll.) dicatat di `THIRD_PARTY_NOTICES` sesuai lisensi masing-masing (MIT/ISC/Apache-2.0). Bila di masa depan ingin memakai rekaman audio nyata, harus aset CC0/public-domain yang disertakan lokal, dengan atribusi & ADR baru.

## Consequences

**Positif**
- Nol aset media eksternal → ukuran kecil, tidak ada masalah lisensi, tidak ada jaringan, privasi terjaga.
- Audio tetap berfungsi offline; kualitas cukup untuk relaksasi.
- Lifecycle audio jelas; exit tidak meninggalkan suara.

**Negatif / risiko**
- Karakter audio prosedural berbeda dari rekaman lo-fi/alam nyata; sebagian pengguna mungkin menginginkan rekaman asli (dapat ditambah sebagai paket CC0 opsional kemudian).
- Implementasi Web Audio berbeda antar WebView; perlu uji di WebKitGTK, WebView2, WKWebView (autoplay policy, AudioContext suspend).
- Noise generation di CPU saat audio berputar dapat menaikkan CPU; buffer 2–3 dtk di-generate sekali per soundscape, bukan tiap frame.
- Grafis prosedural lebih sederhana dari foto; sesuai estetika referensi.

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| Bundel MP3/OGG berlisensi bebas | Menambah ukuran binary, perlu audit lisensi/atribusi; bisa dipertimbangkan sebagai add-on CC0 nanti. |
| Streaming online | Melanggar local-first, butuh jaringan, privasi & ketergantungan eksternal. |
| Aset berlisensi tidak jelas | Tidak dapat diterima. |
| Audio dihasilkan backend Rust | Tidak perlu; Web Audio sudah tersedia di WebView dan low-latency tanpa IPC audio stream. |

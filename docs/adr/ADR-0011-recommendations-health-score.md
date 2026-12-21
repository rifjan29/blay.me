# ADR-0011 — Rule-Based Recommendation Engine & Transparent Health Score

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS REC-01..08, PERF, SEC-07; referensi (HealthRing, kartu insight statis)

## Context

Aplikasi perlu memberi nilai kesehatan perangkat dan saran yang berguna, tetapi tidak boleh mengklaim diagnosis hardware absolut, tidak boleh menyesatkan saat data tidak lengkap, dan tidak boleh melakukan aksi otomatis. ML/cloud tidak sesuai prinsip local-first dan menambah berat. Referensi hanya menampilkan angka `healthScore: 96` dan "Optimal" tanpa perhitungan.

## Decision

1. **Engine murni & deterministik** di `blay-recommendations`: `evaluate(input: &EvalInput, config: &Thresholds) -> Evaluation`. Tidak ada IO, tidak ada jam internal. Input berisi snapshot terbaru, ringkasan window (rata-rata CPU 5 menit, dsb., dari ring buffer/DB), status wellbeing (durasi aktif sejak break terakhir), dan capabilities. `ruleset_version` disertakan di output.
2. **Kategori:** `Good`, `Normal`, `Warning`, `Critical`, `Unavailable` untuk tiap dimensi dan keseluruhan.
3. **Sub-score & bobot default:**

   | Dimensi | Bobot | Sumber | Good | Normal | Warning | Critical |
   |---|---|---|---|---|---|---|
   | CPU | 20 | rata-rata 5 menit | ≤ 50% | ≤ 75% | ≤ 90% | > 90% |
   | RAM | 20 | usage% + tekanan swap | ≤ 65% | ≤ 80% | ≤ 92% | > 92% |
   | Termal | 20 | suhu tertinggi (package/GPU) | ≤ 65°C | ≤ 78°C | ≤ 88°C | > 88°C |
   | Storage | 15 | usage% volume utama | ≤ 75% | ≤ 85% | ≤ 93% | > 93% |
   | Baterai | 15 | health% / level saat tidak charging | sehat ≥ 80 & level ≥ 30 | ≥ 70 / ≥ 20 | < 70 / < 15 | < 60 / < 8 |
   | Wellbeing | 10 | menit aktif berturut-turut sejak break | < 60% target interval | < 100% | < 130% | ≥ 130% |

   Ambang adalah default terdokumentasi (dapat dikonfigurasi lewat kode/setting di fase berikut). Sub-score tiap dimensi 0–100 (dipetakan linier per pita); nilai mentah, status, alasan, dan kontribusi selalu disertakan.
4. **Skor:** `score = round(Σ(effective_weight_i × subscore_i) / Σ effective_weight_i)`; dimensi `Unavailable` dikeluarkan dan bobot dinormalisasi ulang. `coverage_pct = Σ effective_weight / Σ total_weight × 100`.
   - Jika `coverage_pct < 60` **atau** salah satu dari CPU/RAM/Storage tidak tersedia → **jangan tampilkan skor**; tampilkan "Insufficient data" (`Insufficient`).
   - UI menampilkan `coverage_pct` dan label **"Indicative — not a hardware diagnostic"**.
   - Skor keseluruhan = status terburuk yang relevan? Tidak: status keseluruhan diturunkan dari skor (≥80 Good, ≥60 Normal, ≥40 Warning, <40 Critical) sambil tetap menampilkan status per dimensi; `Critical` pada dimensi apa pun memunculkan peringatan meski skor total tinggi.
5. **Rekomendasi** dihasilkan rule dengan output terstruktur: `{id, severity, dimension, title, facts[], suggestion}`. Rule MVP:
   - **CPU tinggi berkelanjutan** (avg 5 menit > 85%): "Aplikasi berat sedang berjalan" — sarankan periksa daftar proses; tidak menyebut nama proses sebagai tindakan.
   - **RAM tinggi + proses dominan** (RAM > 85% dan top proses memakai ≥ 25% dari RAM terpakai): sebut nama proses (teks) + saran tutup aplikasi yang tidak dipakai.
   - **Termal** (Warning/Critical): istirahatkan perangkat, pastikan ventilasi; **tidak** menyarankan ubah fan/governor.
   - **Storage hampir penuh** (> 90%): konfirmasi dan rekomendasi pembersihan manual; tidak menghapus file.
   - **Baterai** (health < 70%, atau level rendah, atau charging pattern): informasi; tidak mengubah kebijakan pengisian.
   - **Wellbeing** (aktif ≥ 130% interval break tanpa break): sarankan istirahat / Relax Mode.
   - Jika dimensi `Unavailable`, tidak ada rekomendasi berbasis dimensi itu.
6. **Rate limiting notifikasi:** peringatan Critical yang sama hanya memicu notifikasi sekali per 15 menit (dicatat di `notification_history`); peringatan lain tidak mengirim notifikasi, hanya tampil di UI.
7. **Tanpa aksi otomatis:** engine tidak memiliki akses ke kontrol sistem; outputnya data untuk dirender. Dilarang menambah aksi "fix otomatis" tanpa persetujuan pengguna eksplisit dan ADR baru.
8. **Persistensi ringan:** skor & coverage harian disimpan di `daily_statistics`; rekomendasi dihitung ulang (tidak disimpan sebagai riwayat panjang). Riwayat notifikasi menyimpan kategori/severity, bukan isi lengkap.
9. **Test:** tabel kasus untuk tiap rule, batas ambang (di bawah/tepat di atas), unavailable/renormalisasi, coverage < 60, determinisme, dan rate limit.

## Consequences

**Positif**
- Dapat dijelaskan sepenuhnya ke pengguna (transparan, dapat diuji, tidak ada black box).
- Jujur saat data minim; tidak ada angka menyesatkan.
- Cepat (mikrodetik), tanpa dependency berat.

**Negatif / risiko**
- Ambang generik bisa kurang cocok untuk sebagian perangkat (workstation panas vs ultrabook) — dapat dikonfigurasi kemudian.
- Bukan diagnosis hardware; pengguna bisa menganggap skor sebagai kebenaran absolut → mitigasi label & breakdown.
- Threshold bisa berubah antar versi (`ruleset_version` dicatat).

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| Skor tunggal tanpa breakdown | Tidak transparan; sulit dipercaya; melanggar requirement. |
| ML/LLM online | Butuh jaringan, privasi buruk, berat, tidak deterministik. |
| Model ML lokal | Data latih & kompleksitas tidak sepadan untuk MVP; risiko false confidence. |
| Auto-fix/optimizer | Melanggar aturan "tidak ada aksi otomatis"; berisiko merusak sesi pengguna. |

# ADR-0001 — Tauri 2 + Rust Backend + React/TypeScript Frontend

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS §2, PERF-01..06, SEC-01..13

## Context

blay.me harus ringan (target idle 50–100 MB), aman, local-first, dan berjalan native di Linux, Windows, macOS. Sebagian besar nilai produk ada di akses hardware/OS yang efisien, sementara UI mengikuti referensi desain React + Tailwind. Electron memberi konsistensi tetapi baseline memori/binary besar dan attack surface lebih luas. Native GUI murni (egui/iced/Slint) sangat ringan tetapi menuntut menulis ulang seluruh komponen desain dan sulit mencapai fidelity glassmorphism/Recharts.

## Decision

1. **Desktop framework:** Tauri 2.
2. **Backend:** Rust; seluruh akses OS, monitoring, wellbeing, rekomendasi, persistensi, window/tray management.
3. **Frontend:** React 18+ dengan TypeScript strict, Vite, Tailwind CSS, Recharts, Lucide Icons; satu bundle statis yang di-embed ke aplikasi.
4. **Tidak menggunakan Electron**, kecuali ditemukan keterbatasan teknis kritis yang tidak dapat diatasi; dalam hal itu harus dibuat ADR baru.
5. Frontend **tidak pernah** memanggil API OS langsung; hanya melalui command/event IPC bertipe (lihat ADR-0009).
6. Recharts hanya dimuat di chunk dashboard (lazy); widget tidak mengimpor Recharts.

## Consequences

**Positif**
- Binary dan baseline memori jauh lebih kecil daripada Electron; memakai WebView yang sudah ada di OS.
- Rust memberi safety untuk parsing data OS, aritmetika waktu, dan konkurensi.
- Ekosistem Tauri 2 menyediakan tray, notification, autostart, single-instance, capability system.
- Reuse desain referensi React/Tailwind hampir langsung.

**Negatif / risiko**
- Perilaku WebView berbeda antar OS (WebKitGTK vs WebView2 vs WKWebView): CSS `backdrop-filter`, Web Audio, transparansi, DPI. Wajib diuji di 3 OS.
- Linux membutuhkan dependensi sistem WebKitGTK 4.1 dan `libayatana-appindicator`/sejenis; packaging lebih rumit.
- Baseline memori WebKitGTK dapat mendekati/melebihi target 50–100 MB; harus diukur (bukan diklaim).
- Tim harus menguasai Rust + TypeScript.

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| Electron | Baseline memori & ukuran besar; bertentangan dengan target resource dan prinsip ringan. |
| Native Rust GUI (egui/iced/Slint) | Fidelity desain rendah untuk glassmorphism/Recharts; biaya implementasi UI jauh lebih besar. |
| Flutter Desktop | Menambah runtime/Dart; akses sensor OS tetap perlu plugin native; tidak sesuai stack yang diminta. |
| Tauri 1 | Tauri 2 adalah versi stabil saat ini dengan capability/permission system dan dukungan mobile/plugin yang lebih baik. |

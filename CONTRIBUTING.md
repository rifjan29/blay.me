# Panduan Kontribusi / Contributing to `blay.me`

Terima kasih sudah mau ikut mengembangkan **blay.me**! Proyek ini terbuka untuk semua kontributor (*bug fix*, fitur baru, perbaikan sensor Windows/macOS/Linux, copywriting, terjemahan, maupun dokumentasi).

---

## Aturan Branch (Wajib Dibaca)

> **Semua Pull Request (PR) dari kontributor WAJIB ditujukan ke branch `develop` — BUKAN langsung ke `main`.**

- **`develop`**: Branch integrasi utama tempat semua fitur & perbaikan kontributor masuk, direview, dan diuji CI 3 OS.
- **`main`**: Branch rilis stabil produksi. Hanya menerima merge dari `develop` atau `hotfix/*` oleh maintainer.
- GitHub Actions (`PR Target Branch Guard`) akan otomatis menolak PR yang langsung menargetkan `main`.

---

## Alur Kontribusi Cepat

1. **Fork** repository `rifjan29/blay.me` ke akun GitHub kamu.
2. **Clone** fork kamu dan ambil branch `develop`:
   ```bash
   git clone git@github.com:<username-kamu>/blay.me.git
   cd blay.me
   git checkout develop
   ```
3. **Buat branch baru dari `develop`** dengan nama deskriptif:
   - Fitur baru: `feat/<nama-singkat>` (contoh: `feat/macos-fan-rpm`)
   - Perbaikan bug: `fix/<nama-singkat>` (contoh: `fix/tray-tooltip-wrapping`)
   - Dokumentasi: `docs/<nama-singkat>`
   ```bash
   git checkout -b feat/nama-fitur-kamu
   ```
4. **Kembangkan & uji secara lokal** (pastikan semua hijau sebelum membuka PR):
   ```bash
   # Frontend: typecheck + lint + color token guard + unit & security tests
   npm ci
   npm run check

   # Rust: format + clippy strict + semua unit & integration tests
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
5. **Commit rapi** mengikuti *Conventional Commits* (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`).
6. **Push & buka Pull Request** ke branch **`develop`** di `rifjan29/blay.me`, lalu isi checklist pada template PR.

---

## Aturan Teknis Proyek (Kontrak Otomatis di CI)

CI akan otomatis memverifikasi prinsip inti `blay.me`:

- **100% Local-First & Privacy-First**: Dilarang menambah `fetch()`, `WebSocket`, `XMLHttpRequest`, telemetry, atau koneksi jaringan di kode frontend/backend runtime (`src/test/securityConfig.test.ts`).
- **Tanpa Subprocess di Rust Produksi**: Dilarang memakai `std::process::Command` di kode Rust produksi (`AC-SEC-06`). Gunakan API sistem native / crate aman.
- **Tanpa `unsafe` di `blay-platform`**: Pertahankan `#![forbid(unsafe_code)]`.
- **Warna Terpusat**: Dilarang menulis literal hex/rgb/hsl di luar `src/theme/tokens.css` (divalidasi oleh `npm run check:colors` dan `theme.test.ts` WCAG AA untuk 9 tema).
- **Sensor Jujur**: Jika sensor tidak didukung OS/hardware, kembalikan `SensorValue::Unavailable(reason)` — jangan pernah memalsukan angka `0%`.
- **Dwibahasa (ID & EN)**: Setiap teks UI baru wajib ditambahkan di `src/i18n/messages.ts` untuk `id` dan `en` (gaya santai, jujur, tidak kaku).
- **Tetap Ringan**: Hindari menambah dependency besar tanpa diskusi terlebih dahulu di Issue.

---

## English Quick Summary

All community Pull Requests **must target `develop`** (not `main`).
1. Fork `rifjan29/blay.me` and branch off `develop` (`feat/...`, `fix/...`, `docs/...`).
2. Run `npm run check` and `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
3. Open a PR targeting `develop` and complete the PR checklist. Keep the app local-first, offline at runtime, token-themed, and lightweight.

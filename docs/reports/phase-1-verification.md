# Phase 1 Verification Report

- **Tanggal:** 2026-12-18
- **Scope:** Phase 1 — fondasi workspace, SQLite/migrasi, design tokens, skeleton Tauri/React, CI.
- **Lingkungan lokal:** Linux (container `whoami`), Node.js v22.14.0, npm 10.9.2, Rust 1.100.1, Tauri CLI 2.13.1.
- **Catatan kejujuran:** Verifikasi otomatis dan smoke test di bawah dijalankan di **Linux**. Windows/macOS belum dijalankan di mesin nyata atau CI remote; workflow matrix sudah ditulis tetapi belum dieksekusi karena repo belum di-push. Phase 2 belum dimulai.

## Hasil Perintah

| Pemeriksaan | Perintah | Hasil |
|---|---|---|
| TypeScript | `npm run typecheck` | lulus |
| ESLint | `npm run lint` | lulus |
| Scan warna hardcoded | `npm run check:colors` | lulus — hanya `src/theme/tokens.css` yang berisi literal warna |
| Test frontend | `npm run test` | lulus — 6 file test, 41 test |
| Build frontend | `npm run build` | lulus — `dist/` terbentuk |
| Format Rust | `cargo fmt --all -- --check` | lulus |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | lulus tanpa warning |
| Test Rust | `cargo test --workspace` | lulus — 8 unit test `blay-core`, 4 unit test `blay-desktop`, 9 test migrasi, 7 test repository |
| Smoke desktop | `npm run tauri dev` (dihentikan setelah window berjalan) | aplikasi terkompilasi dan berjalan; log `blay.me local workspace initialized` |

## Bukti Runtime Lokal

Database dibuat otomatis di `~/.local/share/me.blay.desktop/blay.db`:

- `schema_migrations`: versi `1` (`initial schema`);
- 10 tabel aplikasi + `sqlite_sequence` ada;
- 9 tema built-in ter-seed: `dark:clay`, `dark:flat`, `dark:glass`, `light:clay`, `light:flat`, `light:glass`, `neon:clay`, `neon:flat`, `neon:glass`;
- `settings.theme.active_id = "dark:glass"`;
- `system_snapshots` kosong (0 baris) — tidak ada data mock/simulasi yang ditulis;
- log lokal: `blay.me local workspace initialized version="0.1.0"`.

## Cakupan Test Penting

- **Migrasi:** fresh DB (semua tabel/index), idempoten, incremental berurutan, rollback seluruh statement + versi saat migrasi gagal, penolakan urutan definisi tidak valid, penolakan skema lebih baru, persistensi file + pragma WAL/NORMAL/foreign_keys.
- **Repository:** seed 9 tema berurutan, simpan/ganti tema aktif di settings, tolak tema tidak dikenal, tolak baris tema yang kolomnya tidak konsisten, round-trip settings JSON scalar, tolak key/JSON rusak.
- **Domain:** `SensorValue` unavailable membawa alasan (bukan 0), parsing `ThemeId`, 9 built-in theme, label window tertutup.
- **Tema:** 9 blok token lengkap, kontras teks utama/sekunder/muted dan accent terhadap latar ≥ 4.5:1, metadata 3 warna × 3 surface + 3 preset, penolakan ID tema tidak dikenal.
- **ThemeProvider:** apply tema live, persist via command IPC, error tidak mengubah tema lama, mode preview tanpa persist.
- **App shell:** status loading, error + retry, penolakan tema tersimpan yang tidak dikenal, render dashboard tanpa angka metrik palsu.
- **Kontrak keamanan:** identifier, CSP produksi/dev, capability hanya event listen/unlisten, tidak ada dependensi plugin fs/shell/http/process/clipboard.

## Belum Terverifikasi / Pending

- CI matrix 3 OS belum dieksekusi di GitHub Actions.
- Build/launch manual Windows 10/11 dan macOS 12+ belum dilakukan.
- Audit dependensi Rust (`cargo audit`/`cargo deny`) belum dijalankan; `npm audit --omit=dev` melaporkan 0 vulnerability saat verifikasi.
- Semua fitur Phase 2–4 sengaja belum ada.

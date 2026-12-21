## Ringkasan Perubahan
<!-- Jelaskan singkat apa yang diubah dan alasannya -->

## Jenis Perubahan
- [ ] Bug fix (`fix:`)
- [ ] Fitur baru (`feat:`)
- [ ] Perbaikan UI/UX atau copywriting (`style:` / `refactor:`)
- [ ] Dokumentasi / tooling (`docs:` / `chore:`)

## Checklist Wajib Sebelum Review
- [ ] Target branch PR adalah **`develop`** (bukan `main`)
- [ ] `npm run check` lulus (typecheck, eslint, color token guard, unit & security tests)
- [ ] `cargo fmt --all -- --check` dan `cargo clippy --workspace --all-targets -- -D warnings` lulus
- [ ] `cargo test --workspace` lulus
- [ ] Tidak menambah koneksi jaringan/telemetry/subprocess baru
- [ ] Teks baru tersedia dalam Bahasa Indonesia (`id`) dan English (`en`) jika menyentuh UI

## Screenshot / Bukti Uji (Jika Mengubah UI atau Perilaku OS)
<!-- Lampirkan screenshot / info OS (Linux Wayland/X11, Windows 11, macOS Apple Silicon/Intel) -->

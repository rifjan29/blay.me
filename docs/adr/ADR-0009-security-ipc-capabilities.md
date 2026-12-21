# ADR-0009 — Security Model, IPC Validation, Tauri Capabilities & CSP

- **Status:** Proposed
- **Tanggal:** 2026-12-18
- **Terkait:** SRS SEC-01..13, DATA-10/11, §11 aturan proyek; `02-architecture.md` §10, §13

## Context

Aplikasi desktop lokal tetap memiliki attack surface: WebView merender data dari OS (nama proses), IPC bisa disalahgunakan bila frontend terkompromi (XSS/dependency berbahaya), dan fitur seperti monitoring menyentuh data perangkat. Prinsip proyek: local-first, no cloud, no telemetry, no hidden collection, no remote command execution, least privilege. Tauri 2 menyediakan capability/permission system, tetapi command Rust kustom dan konfigurasi CSP tetap tanggung jawab aplikasi.

## Decision

1. **Tanpa jaringan:** tidak ada plugin HTTP/WebSocket/upload; tidak ada crate HTTP client di backend; tidak ada aset/font/audio eksternal; CSP melarang koneksi keluar. Auto-update berjaringan tidak ada di MVP.
2. **Tanpa plugin berbahaya ke frontend:** tidak ada `tauri-plugin-fs`, `-shell`, `-process`, `-http`, `-opener` yang diekspos. Autostart dan notification memakai plugin resmi dengan capability yang dibatasi per window. Dialog file (bila nanti diperlukan untuk export) dilakukan di Rust dengan dialog native, bukan path bebas dari frontend.
3. **Custom commands sebagai satu-satunya API:** semua operasi ada di `src-tauri/src/commands/`; tiap handler:
   - menerima `WebviewWindow` dan memeriksa `label` terhadap allowlist command (mis. `widget_set_geometry` hanya dari `widget`; `update_setting` hanya dari `main`);
   - memvalidasi input: `#[serde(deny_unknown_fields)]`, enum tertutup, batas numerik/panjang string, whitelist key setting; menolak dengan `AppError(Validation)` tanpa panic;
   - tidak menerima path filesystem, URL, perintah shell, atau SQL dari frontend.
4. **Capabilities minimal per window** (`src-tauri/capabilities/*.json`):
   - `widget`: event listen/unlisten; `core:window:allow-start-dragging` (jika drag native dari JS; bila drag diimplementasikan via command Rust, permission ini tidak diperlukan).
   - `main`: event listen/unlisten.
   - `relax`: event listen/unlisten (fullscreen diatur Rust lewat command).
   - Tidak ada capability untuk `fs`, `shell`, `http`, `process`, `os`, `clipboard` pada MVP. `default` capability dihapus/dipersempit.
5. **CSP** di `tauri.conf.json`:
   `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self' ipc: http://ipc.localhost; media-src 'none'; object-src 'none'; frame-src 'none'; base-uri 'self'; form-action 'none'`
   (`style-src 'unsafe-inline'` dibutuhkan untuk CSS variable/inline style React; tidak ada inline script. `media-src 'none'` karena audio Relax dihasilkan Web Audio, bukan file.)
6. **Rendering aman:** React merender nama proses/pesan error sebagai teks; tidak ada `dangerouslySetInnerHTML`, `eval`, `new Function`, atau memuat skrip eksternal. Event payload tidak memuat HTML.
7. **Izin OS:** tidak meminta akses yang tidak perlu. macOS: tanpa Accessibility, tanpa Screen Recording, tanpa Automation; hanya notifikasi (saat fitur dipakai). Tidak ada elevasi root/admin; fitur yang membutuhkannya tetap Unavailable.
8. **Logging lokal:** `tracing` + file rolling di `logs/` app data; rotasi harian, retensi 7 hari, default INFO; tidak mencatat isi input, judul jendela, URL, command line proses, atau payload sensor penuh. Log tidak pernah dikirim keluar.
9. **DB & backup:** file di app data user dengan izin user-only; backup hanya di direktori app data (atau lokasi yang dipilih pengguna lewat dialog native di fase berikut, dengan validasi); tidak ada path arbitrer.
10. **Supply chain:** lockfile commit (`Cargo.lock`, `package-lock.json`); `cargo audit`, `cargo deny` (advisories, licenses, bans), `npm audit`; dependensi diminimalkan dan ditinjau; versi dipin; CI menjalankan audit. Tidak ada `build.rs` dari crate asing yang dieksekusi tanpa disadari (review dependensi baru).
11. **Rate limit & abuse:** command dipanggil wajar; aksi mahal (backup, delete history) tidak dapat dipicu loop dari frontend tanpa konsekuensi (debounce/guard di Rust); event tidak membawa data sensitif berlebih.
12. **Docker (Phase 5) bukan MVP:** bila diimplementasikan, akses socket Docker (setara root) harus opt-in eksplisit, read-only endpoint, tanpa eksekusi perintah, dan melalui ADR terpisah.

## Threat Model Ringkas

| Ancaman | Vektor | Kontrol |
|---|---|---|
| XSS via nama proses / pesan OS | Data OS dirender di React | React text escaping; tanpa `dangerouslySetInnerHTML`; CSP `script-src 'self'` |
| Frontend terkompromi memanggil API OS | IPC | Capability minimal; command allowlist per label; validasi input ketat; tidak ada fs/shell/http |
| Path traversal | Command backup/export | Tidak menerima path dari frontend pada MVP; path dikonstruksi Rust dari app data dir |
| Injection ke SQL | Input setting/filter | Prepared statement + binding; whitelist enum |
| Resource exhaustion | Setting interval ekstrem, spam command | Batas minimum interval, guard/debounce, validasi rentang |
| Kebocoran data | Log, DB, backup, network | Tanpa network; log tanpa data sensitif; skema data minimal; file user-only |
| Supply chain | Dependency berbahaya | Audit, lockfile, minimal deps, review |
| Privilege escalation | Sensor butuh root | Tidak ada elevasi; Unavailable |
| Remote command execution | Tidak ada channel masuk | Tidak ada server/listener/updater jaringan |
| Notifikasi palsu | Payload dari frontend | Payload notifikasi dibentuk Rust; frontend hanya memilih aksi enum |

## Consequences

**Positif**
- Attack surface kecil dan dapat diaudit; frontend tidak punya kemampuan sistem langsung.
- Data pengguna tidak keluar dari perangkat.

**Negatif / risiko**
- Semua fitur harus melalui command Rust (lebih banyak boilerplate daripada memakai plugin siap pakai).
- `style-src 'unsafe-inline'` merupakan kompromi yang dibutuhkan untuk token/inline style; risiko diminimalkan karena tidak ada script inline & CSP `script-src 'self'`.
- Tanpa auto-update, pengguna harus memperbarui manual (risiko versi lama).

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| Plugin `fs`/`shell`/`http` siap pakai | Memperluas capability frontend jauh melebihi kebutuhan. |
| `tauri-plugin-sql` | SQL langsung dari frontend; melanggar boundary. |
| Server lokal/websocket untuk UI | Menambah attack surface & port; tidak perlu karena ada IPC Tauri. |
| CSP longgar (`unsafe-eval`, connect-src *) | Tidak dapat diterima untuk aplikasi privacy-first. |

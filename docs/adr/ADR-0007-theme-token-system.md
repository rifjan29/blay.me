# ADR-0007 — Two-Axis CSS Token Theme System

- **Status:** Proposed (bergantung pada persetujuan D-01)
- **Tanggal:** 2026-12-18
- **Terkait:** SRS THEME-01..09, A11Y-01..03; referensi `COLOR_THEMES × SURFACE_STYLES`; `02-architecture.md` §8

## Context

Referensi mendefinisikan 3 color theme (dark, light, neon) × 3 surface style (glass, flat, clay) dan me-resolve-nya menjadi objek token di JavaScript. Spesifikasi menyebut "Three Theme System: Dark Glass, Light Glass, Neon Accent", dan mewajibkan token terpusat, tanpa warna hardcoded di komponen, ganti tema tanpa restart, persist di SQLite, serta preview di Settings. Objek token JS di referensi membuat komponen bergantung pada prop `theme` dan masih menyisakan banyak literal warna inline (mis. HUD Relax, `<option>`, border divide). Mengganti tema lewat class Tailwind per komponen (`dark:`) tidak menskala ke 9 kombinasi.

## Decision

1. **Satu sumber token: CSS custom properties** di `src/theme/tokens.css`. Blok selector:
   `:root[data-color="dark"|"light"|"neon"][data-surface="glass"|"flat"|"clay"] { --color-*, --surface-*, --border-*, --shadow-*, --radius-*, --blur-*, --text-*, ... }`.
   Semua 9 kombinasi didefinisikan lengkap dan memiliki set kunci yang identik (diverifikasi test).
2. **Dua sumbu, tiga preset utama:**
   - Dark Glass = `dark` + `glass`; Light Glass = `light` + `glass`; Neon Accent = `neon` + `glass`.
   - Surface style (Glass/Flat/Clay) diekspos sebagai kustomisasi lanjutan (jika D-01 disetujui). Bila tidak, hanya 3 blok `glass` yang diekspos tetapi struktur dua-sumbu tetap dipertahankan.
3. **Token mencakup:** canvas & wallpaper gradien, surface (`windowBg`, `sidebarBg`, `cardBg`, `elevatedBg`, `widgetBg`, `trackBg`), border (`border`, `borderStrong`), shadow (`window`, `card`, `widget`, `button`, `track`), radius (`window`, `card`, `button`, `badge`, `widget`), `backdropFilter`, warna aksen & semantik (`accent`, `accentBright`, `accentText`, `accentSoft`, `accentBorder`, `secondary`, `tertiary`, `warn`, `warnSoft`, `danger`, `dangerSoft`), teks (`textPrimary`, `textSecondary`, `textMuted`), flag `--chart-glow` (0/1 atau nilai shadow), tipografi (font stack sistem + mono; tanpa web font).
4. **Komponen hanya memakai token** lewat utility Tailwind yang dipetakan ke `var(--...)` atau inline style `var(--...)`. **Dilarang** literal `#hex`, `rgb(`, `hsl(` di `src/` di luar `src/theme/` (dan SVG scene Relax yang memang karya gambar mandiri). CI test memindai pelanggaran.
5. **Persistensi & live switch:**
   - Tabel `themes` di-seed 9 kombinasi (`dark:glass` … `neon:clay`) dengan `is_builtin=1`, kolom `color_theme`, `surface_style`.
   - `settings["theme.active_id"]` menunjuk baris aktif; `settings["theme.follow_system"]` boolean opsional.
   - `set_theme(theme_id)` memvalidasi id ada di DB → update setting → emit `theme:changed` ke semua window. Frontend mengubah `document.documentElement.dataset.color/surface`; tidak perlu reload.
   - **Tanpa flash:** tema aktif diketahui sebelum paint (state awal disuntikkan Rust/initialization script atau window ditampilkan setelah theme siap — dipilih setelah verifikasi Phase 1).
6. **System mode:** `matchMedia('(prefers-color-scheme: dark)')` → dark:glass / light:glass. Perubahan OS langsung diterapkan bila `follow_system=true`.
7. **Preview di Settings:** kartu miniature dirender memakai token kombinasi yang dipreview (atribut `data-color`/`data-surface` pada wrapper preview), jadi preview selalu identik dengan tampilan sebenarnya.
8. **Aksesibilitas:** kontras teks utama/sekunder di setiap tema ≥ WCAG AA (diverifikasi perhitungan di test); status tidak hanya warna; focus ring token; `prefers-reduced-motion` menonaktifkan transisi non-esensial.
9. **Tipografi & density:** font sistem (UI) + monospace sistem dengan `font-variant-numeric: tabular-nums` untuk angka; ukuran mengikuti referensi (12–14 px body, kartu padat) tanpa memuat font eksternal (privasi & ukuran).

## Consequences

**Positif**
- Ganti tema instan dan konsisten di semua komponen; 9 kombinasi hampir gratis setelah token ada.
- Tidak ada prop drilling `theme`; komponen lebih sederhana.
- Test dapat memverifikasi kelengkapan token, kontras, dan tidak adanya warna hardcoded.
- Preview Settings memakai kode render yang sama dengan aplikasi.

**Negatif / risiko**
- Inline style CSS variable tetap diperlukan untuk beberapa kasus (gradien wallpaper, shadow kompleks); tetap terpusat di token.
- `backdrop-filter` (glass) mahal di sebagian WebKitGTK; disediakan opsi/clay/flat dan pengukuran performa; blur hanya pada area kecil.
- Kontras tema Neon & Light perlu kalibrasi agar lulus AA.
- Perubahan token adalah perubahan global; butuh disiplin review.

## Alternatives Considered

| Alternatif | Alasan ditolak |
|---|---|
| Objek token JS + prop `theme` (seperti referensi) | Prop drilling, mudah bocor literal warna, re-render lebih banyak; tidak ada enforcement terpusat. |
| Class Tailwind `dark:` per komponen | Ledakan kombinasi (2–9 tema), hardcoded di komponen, sulit dipreview. |
| CSS-in-JS runtime (styled-components/emotion) | Menambah runtime/bundle & kompleksitas; tidak perlu untuk token statis. |
| Hanya 3 kombinasi tetap | Membuang fleksibilitas surface dari referensi; tetap bisa dilakukan dengan struktur yang sama (D-01). |

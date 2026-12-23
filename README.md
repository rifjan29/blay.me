<div align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="blay.me 3D mascot" width="112" height="112" />
  <h1>blay.me</h1>
  <p><strong>Laptop adem, kepala ikut waras.</strong></p>
  <p>
    Teman kerja 3D lokal di desktop untuk <strong>Linux, Windows, dan macOS</strong>.<br />
    Pantau kesehatan laptop, jaga ritme kerja, dan ditemani maskot 3D interaktif yang bisa ngomong — <strong>100% offline, super ringan (~9 MB), tanpa akun, tanpa cloud.</strong>
  </p>

  <p>
    <img src="https://img.shields.io/badge/Tauri-2.13-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2" />
    <img src="https://img.shields.io/badge/Rust-1.92+-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
    <img src="https://img.shields.io/badge/React-19-61DAFB?style=flat-square&logo=react&logoColor=black" alt="React 19" />
    <img src="https://img.shields.io/badge/OS-Linux%20%7C%20Windows%20%7C%20macOS-10B981?style=flat-square" alt="Cross-Platform" />
    <img src="https://img.shields.io/badge/Privacy-100%25%20Local--First-059669?style=flat-square" alt="100% Local-First" />
    <img src="https://img.shields.io/badge/License-MIT-blue?style=flat-square" alt="MIT License" />
  </p>

  <p>
    <a href="#instalasi-super-mudah"><strong>Instalasi Cepat</strong></a> ·
    <a href="#kenapa-blayme"><strong>Fitur Utama</strong></a> ·
    <a href="#cara-pakai-30-detik-paham"><strong>Cara Pakai</strong></a> ·
    <a href="#privasi--uninstall"><strong>Privasi & Uninstall</strong></a> ·
    <a href="#kontribusi-open-source"><strong>Kontribusi</strong></a> ·
    <a href="#untuk-developer"><strong>Developer</strong></a>
  </p>
</div>

---

## Kenapa `blay.me`?

Kebanyakan aplikasi system monitor tampil kaku kayak spreadsheet, makan RAM setengah gigabyte, atau minta login cloud cuma buat lihat suhu CPU.

`blay.me` dibuat sebaliknya: **ringan, jujur, dan kerasa kayak punya teman duduk di sebelah meja.**

- **Langsung tampil sebagai floating widget kaca (`smoked-glass`)** — bukan dashboard raksasa yang menuhin layar.
- **Copywriting santai & sedikit satir ala budak korporat** (tersedia **Bahasa Indonesia** default + **English**): dari *"Santuy maksimal"* sampai *"RAM penuh kayak KRL jam pulang kantor"* dan *"Baterai udah ngetik surat resign"*.
- **Minimize bersih ke System Bar** — saat dikecilkan, tidak ada lagi pill mengambang yang menghalangi aplikasi lain; status langsung menempel di sebelah ikon Wi-Fi/Baterai sebagai **`14% · 50°C · Santuy`**.
- **Sensor jujur tanpa angka palsu** — sensor yang memang tidak ada di hardware ditampilkan **`N/A`** beserta alasannya, bukan dipalsukan jadi `0%`.

---

## Fitur Utama

### 1. Living Mascot 3D (12 Ekspresi Real-Time) + Suara Cowok Santai (100% Offline)
- **Volumetric 3D tanpa WebGL/VRAM**: Kepala & mata maskot melirik mengikuti kursor (*rAF zero-re-render eye-tracking* + *3D tilt*), otomatis pause animasi saat jendela tidak aktif agar CPU tetap rendah.
- **12 Ekspresi Kondisi Nyata**: `Happy`, `Sleepy`, `Focus`, `Relaxed`, `Concerned`, `Excited`, `Celebrating`, `Rainy` *(membawa payung saat hujan!)*, `Low Battery`, `High CPU`, `High RAM`, dan `Break Time`.
- **28 klip suara manusia cowok santai** (14 Bahasa Indonesia + 14 English) tertanam langsung di dalam binary — **0 internet saat dipakai**, anti-tumpuk, dan langsung berhenti saat tombol **Mute 1-klik** ditekan (aman buat meeting kantor).
- **Aksi teman kerja harian**:
  - **Klik Maskot**: membuka/menutup **Panel Companion** di samping widget tanpa memenuhi layar.
  - **Kopi**: traktir kopi (muncul cangkir kopi ngebul + reaksi segar).
  - **Elus**: reaksi hangat + hati melayang.
  - **Mood Check-In** (`Gaspol` / `Mumet` / `Ngantuk`): menyapa sesuai jam & hari (Senin pagi, jam makan siang, lembur malam, weekend).
  - **Pemandu Napas 15 Detik**: kalau lagi `Mumet`, badan maskot 3D memandu tarik-tahan-buang napas langsung di widget.
  - **Peka momen nyata**: otomatis bereaksi saat charger dicolok/dicabut, baru balik dari idle/lock, atau selesai sesi fokus.
  - **Memori lokal *Rekan Lembur***: bebas ganti nama maskot & panggilanmu (`Anak Magang` → `Teman Sebangku` → `Partner Lembur` → `Sobat Kental` → `Co-Founder Kopi`).

### 2. Monitoring Real-Time & Live Top Bar
- **Floating Widget (`380 × 412 px`, lebar fleksibel `320–640 px`)**: Sparkline gradasi untuk **CPU**, **RAM**, dan **Jaringan**, 3 tile simetris **Disk · Suhu · Baterai**, plus ring ritme kerja + tombol 1-klik **Fokus** & **Santai**.
- **Adaptive Minimize-to-Bar Lintas OS**:
  - **Linux (GNOME + AppIndicator / KDE / XFCE / Waybar)**: jendela widget hilang total → tampil di Top Bar sebelah Wi-Fi/Baterai sebagai `[maskot] 14% · 50°C · Santuy`.
  - **macOS**: tampil native di Menu Bar kanan atas (`14% · 50°C · Chill`), **klik kiri 1x** langsung buka/sembunyikan widget.
  - **Windows**: tampil di System Tray kanan bawah dengan ikon maskot ber-dot status (hijau/kuning/merah) + hover tooltip satir + **klik kiri 1x** toggle widget.
- **Polling super hemat**: saat widget disembunyikan ke top bar, proses/GPU/network berhenti total — hanya CPU (5 dtk) & suhu (10 dtk) agar konsumsi CPU tetap ~0%.

### 3. Expandable Side-by-Side Companion Panel & Mode Aktivitas
Widget utama tetap ringkas (`380 × 412 px`). Klik maskot atau tombol panel kanan untuk memperluas laci Companion (`+360 px`) dengan 7 tab modular (bisa di-show/hide per modul):
- **Mode Santai vs Mode Fokus (Pomodoro)**:
  - **Mode Santai**: penggunaan desktop normal tanpa memblokir aplikasi atau mengunci layar, notifikasi kalem.
  - **Mode Fokus**: timer Pomodoro (`25/5`, `50/10`, custom), tracking durasi fokus, menahan notifikasi ringan, perayaan saat selesai, dan bisa keluar kapan saja.
  - **Ruang Rehat (*Break Sanctuary*)** opsional: layar penuh tenang dengan 5 foto alam + 4 audio Lo-Fi/alam prosedural Web Audio.
- **Smart Weather Companion**: cuaca berdasarkan lokasi manual (atau deteksi otomatis dengan izin eksplisit), prakiraan per jam & harian, peluang hujan, peringatan cuaca ekstrem (Open-Meteo lewat backend Rust + cache SQLite lokal).
- **Prayer & Ramadan Companion (100% Opsional & Offline)**: jadwal Subuh–Isya, Imsak, countdown, kalender Hijriah, metode Kemenag/MWL/ISNA/Umm al-Qura/Egyptian/Karachi/Singapore, offset manual, pengingat Sahur/Berbuka & puasa Senin–Kamis, nada azan opsional (nonaktif secara default).
- **Daily Life Reminders**: pengingat minum air, makan, istirahat, peregangan, tidur, jam kerja, dan pengingat custom berulang (interval / jam tertentu + snooze).
- **Blay Sense & Notification Intelligence**: rule engine lokal (tanpa AI API) dengan prioritas `Critical / Important / Normal / Low`, Do Not Disturb, Quiet Hours, cooldown, deduplikasi, frekuensi maskot, dan riwayat notifikasi.
- **Developer Companion (Opsional)**: pantau Docker container, penggunaan RAM/CPU/disk Docker (read-only socket/pipe, stop container butuh konfirmasi eksplisit, tidak pernah hapus file/volume), branch Git workspace lokal, dan status port dev server.
- **12 Tema Bawaan**: 3 tema signature baru (**Mono**, **Soft**, **Terminal**) + 9 tema existing (`Dark / Light / Neon` × `Glass / Flat / Clay`) — seluruhnya lolos kontras WCAG AA `≥ 4.5:1`.

### 4. Independent Desktop Pet Companion (Mode Singgah: Jalan Masuk → Beraksi → Menghilang)
- **Mampir tanpa mengganggu kerjaan**: maskot berjalan masuk dari tepi area, menyapa atau bereaksi sebentar, lalu berjalan keluar dan menyembunyikan jendelanya total (`0% CPU` saat istirahat di antara kunjungan). Di Wayland menggunakan lintasan horizontal transparan *100% click-through* (`340 × 132 px`), sedangkan di Windows, macOS, dan Linux X11 berada di pojok layar (`128 × 128 px`) dengan *click-through* otomatis di luar tubuh maskot.
- **Interaksi natural**: lirik & reaksi ke kursor (Windows, macOS, Linux X11), klik/elus (tahan 0.45 dtk), klik kanan untuk menyuruh jalan pulang lebih cepat, seret posisi, klik ganda untuk buka Dashboard, otomatis sembunyi saat layar penuh / Mode Fokus / Quiet Hours, serta otomatis muncul kembali membawa reaksi cerdas saat hujan, waktu salat, CPU/RAM/baterai kritis, atau sesi fokus selesai.
- **Kontrol lengkap di Pengaturan**: aktif/nonaktif pet, free roaming, screen-edge surprises, cursor interaction, kecepatan jalan, quiet hours, dan tombol *Reset posisi maskot*.

---

## Instalasi Super Mudah

Pilih salah satu cara di bawah — dari **1 klik** sampai build dari source.

### Cara 1: Download Installer (Paling Mudah — Tanpa Terminal)

Buka halaman **[GitHub Releases](https://github.com/rifjan29/blay.me/releases/latest)** lalu unduh sesuai OS kamu:

| OS | File Installer | Cara Pasang |
| :--- | :--- | :--- |
| **Windows 10 / 11** | `blay.me_x.x.x_x64-setup.exe` atau `.msi` | Double-click installer → selesai, buka dari Start Menu |
| **macOS (Apple Silicon / Intel)** | `blay.me_x.x.x_aarch64.dmg` / `x64.dmg` | Buka `.dmg` → tarik `blay.me` ke folder **Applications** |
| **Linux (Ubuntu / Debian)** | `blay.me_x.x.x_amd64.deb` | Double-click atau `sudo apt install ./blay.me_*.deb` |
| **Linux (Distro Lain)** | `blay.me_x.x.x_amd64.AppImage` | `chmod +x blay.me_*.AppImage && ./blay.me_*.AppImage` |

---

### Cara 2: Instalasi 1 Perintah (Otomatis)

Installer otomatis akan mengambil rilis terbaru bila tersedia, atau langsung build versi release produksi + memasang ikon dan shortcut menu aplikasi.

**Linux & macOS:**
```bash
curl -fsSL https://raw.githubusercontent.com/rifjan29/blay.me/main/scripts/install.sh | bash
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/rifjan29/blay.me/main/scripts/install.ps1 | iex
```

> **Tip pengguna GNOME (Ubuntu / Fedora / Arch Wayland):** Installer Linux otomatis mengaktifkan extension bawaan `ubuntu-appindicators@ubuntu.com` / `appindicatorsupport` jika tersedia agar status live **`14% · 50°C · Santuy`** langsung muncul di Top Bar sebelah Wi-Fi/Baterai.

---

### Cara 3: Clone & Build Sendiri dari Source

#### 1. Siapkan Prasyarat (Sekali Saja)
- **Node.js 22+** (<https://nodejs.org/>)
- **Rust 1.92+** (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
- **Library sistem sesuai OS**:

<details>
<summary><strong>Linux — Ubuntu / Debian / Pop!_OS</strong></summary>

```bash
sudo apt-get update && sudo apt-get install -y --no-install-recommends \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev \
  libxdo-dev libssl-dev libgtk-3-dev build-essential curl wget file
```
</details>

<details>
<summary><strong>Linux — Fedora</strong></summary>

```bash
sudo dnf install -y webkit2gtk4.1-devel libayatana-appindicator-gtk3-devel \
  librsvg2-devel libxdotool-devel openssl-devel gtk3-devel gcc-c++
```
</details>

<details>
<summary><strong>Linux — Arch / CachyOS / Manjaro</strong></summary>

```bash
sudo pacman -S --needed webkit2gtk-4.1 libayatana-appindicator librsvg xdotool openssl gtk3 base-devel
```
</details>

<details>
<summary><strong>macOS & Windows</strong></summary>

- **macOS 12+**: `xcode-select --install`
- **Windows 10/11**: WebView2 Runtime (sudah bawaan Windows 11) + Visual Studio Build Tools (*Desktop development with C++*).
</details>

#### 2. Clone & Install 1 Perintah

```bash
git clone git@github.com:rifjan29/blay.me.git
cd blay.me
./scripts/install.sh --from-source
```

*(Di Windows PowerShell: `.\scripts\install.ps1 -FromSource`)*

Setelah selesai, langsung jalankan dari menu Aplikasi (**blay.me**) atau ketik di terminal:

```bash
blay-me
```

> **Catatan penting jika build manual tanpa script:** Selalu gunakan fitur `tauri/custom-protocol` agar binary memakai aset produksi (bukan mencoba koneksi ke `localhost:1420`):
> ```bash
> npm ci && npm run build
> cargo build --release --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
> ```

---

## Cara Pakai (30 Detik Paham)

| Aksi | Caranya |
| :--- | :--- |
| **Geser posisi widget** | Tahan dan seret bar atas widget (`blay.me`) |
| **Kecilkan ke Top Bar / Tray** | Klik tombol **`−`** di pojok kanan atas widget |
| **Buka lagi dari Top Bar / Tray** | Klik ikon maskot di Top Bar/Tray (atau jalankan `blay-me`) |
| **Ajak ngobrol maskot 3D** | Klik langsung maskot, atau tekan **`Kopi`**, **`Elus`**, **`Mood`** |
| **Mute suara saat meeting** | Klik ikon speaker di header widget (langsung sunyi seketika) |
| **Atur ukuran, tema, nama & tes suara** | Klik ikon slider (opsi) di header widget |
| **Buka Dashboard lengkap** | Klik area isi widget atau ikon kotak Dashboard |
| **Keluar dari Mode Santai** | Tekan tombol **`Esc`** |

---

## Privasi & Uninstall

### 100% Di Perangkatmu
- **Tersimpan lokal saja**: pengaturan, tema, posisi window, statistik metrik per menit/jam/hari, sesi fokus & rehat, profil *Rekan Lembur*, dan backup SQLite manual (7 terbaru).
- **Tidak pernah dikumpulkan**: akun, telemetry/analytics, screenshot, keylogger, judul window, URL, argumen proses, SSID Wi-Fi, atau koneksi keluar ke internet saat aplikasi berjalan.

**Lokasi data lokal:**
- Linux: `~/.local/share/me.blay.desktop/`
- Windows: `%APPDATA%\me.blay.desktop\`
- macOS: `~/Library/Application Support/me.blay.desktop/`

### Uninstall Cepat

```bash
# Linux & macOS
./scripts/install.sh --uninstall
```

```powershell
# Windows (PowerShell)
.\scripts\install.ps1 -Uninstall
```

*(Data lokal di folder di atas sengaja tidak dihapus otomatis agar backup-mu aman; hapus manual bila ingin bersih total.)*

---

## Untuk Developer

### Jalankan Mode Development
```bash
npm ci
npm run tauri dev
```

### Suite Verifikasi Lengkap
```bash
# Frontend (TypeScript + ESLint + Color Token Guard + 114 Vitest tests + Security Contracts)
npm run check

# Rust Workspace (format + clippy strict + seluruh unit & integration test)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Arsitektur Ringkas
```text
blay.me/
├── src/                      # Frontend React 19 + TypeScript + Tailwind v4
│   ├── components/ui/        # BlayMascot3D, BlayMark, Sparkline
│   ├── lib/                  # soundEffects (Web Audio voice pack), companion, ipc/
│   ├── i18n/                 # Copywriting dwibahasa ID (default) & EN
│   ├── theme/                # tokens.css (satu-satunya sumber warna, 9 tema)
│   └── windows/              # WidgetApp, DashboardApp, RelaxApp
├── src-tauri/                # Tauri 2 shell: tray live bar, window manager, IPC, embedded voices
├── crates/                   # Workspace Rust modular (domain murni, storage, monitoring, wellbeing, health)
├── scripts/                  # install.sh, install.ps1, check-hardcoded-colors.mjs
├── .github/workflows/        # ci.yml (3 OS matrix) & release.yml (auto build .deb/.AppImage/.dmg/.msi)
└── docs/                     # SRS, arsitektur, 12 ADR, laporan verifikasi, checklist QA
```

### Dokumentasi Teknis Lengkap
- Arsitektur & Kontrak: [`docs/02-architecture.md`](docs/02-architecture.md) · [`docs/adr/README.md`](docs/adr/README.md)
- QA Manual & Benchmark: [`tests/manual/`](tests/manual/) · [`tests/benchmarks/measure-linux.sh`](tests/benchmarks/measure-linux.sh)
- Lisensi Pihak Ketiga: [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)

---

## Kontribusi (Open Source)

`blay.me` dirilis di bawah **[MIT License](LICENSE)** dan terbuka untuk siapa saja yang ingin ikut berkontribusi!

- **Aturan penting**: Semua Pull Request (PR) dari kontributor **wajib ditujukan ke branch `develop`** (bukan langsung ke `main`).
- Baca panduan lengkap di **[CONTRIBUTING.md](CONTRIBUTING.md)** dan **[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)** sebelum membuka PR.

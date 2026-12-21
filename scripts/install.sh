#!/usr/bin/env bash
# blay.me 1-command installer & uninstaller for Linux and macOS.
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/rifjan29/blay.me/main/scripts/install.sh | bash
#   ./scripts/install.sh                 # install (prebuilt release if available, else build from source)
#   ./scripts/install.sh --from-source   # force local release build from source
#   ./scripts/install.sh --uninstall     # remove installed binary, desktop entry, and icons

set -euo pipefail

REPO_OWNER="rifjan29"
REPO_NAME="blay.me"
REPO_HTTPS="https://github.com/${REPO_OWNER}/${REPO_NAME}.git"
APP_ID="me.blay.desktop"
BIN_NAME="blay-me"
INSTALL_BIN_DIR="${HOME}/.local/bin"
INSTALL_BIN="${INSTALL_BIN_DIR}/${BIN_NAME}"
DESKTOP_DIR="${HOME}/.local/share/applications"
DESKTOP_FILE="${DESKTOP_DIR}/${APP_ID}.desktop"
ICON_BASE="${HOME}/.local/share/icons/hicolor"

MODE="auto"
for arg in "$@"; do
  case "$arg" in
    --from-source) MODE="source" ;;
    --uninstall) MODE="uninstall" ;;
    -h|--help)
      cat <<'EOF'
blay.me installer (Linux & macOS)

Options:
  (default)        Install blay.me (prefers latest GitHub Release, falls back to local build)
  --from-source    Build and install directly from source code
  --uninstall      Remove installed blay-me binary, launcher entry, and icons
  -h, --help       Show this help message
EOF
      exit 0
      ;;
    *)
      echo "Unknown option: $arg (use --help)" >&2
      exit 1
      ;;
  esac
done

info() { printf '\033[1;32m==>\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m[!]\033[0m %s\n' "$*"; }
err()  { printf '\033[1;31m[x]\033[0m %s\n' "$*" >&2; }

OS="$(uname -s)"
ARCH="$(uname -m)"

if [ "$MODE" = "uninstall" ]; then
  info "Menghapus instalasi blay.me..."
  pkill -x "$BIN_NAME" 2>/dev/null || true
  rm -f "$INSTALL_BIN" "$DESKTOP_FILE"
  rm -f "${ICON_BASE}/32x32/apps/${APP_ID}.png" \
        "${ICON_BASE}/128x128/apps/${APP_ID}.png" \
        "${ICON_BASE}/256x256/apps/${APP_ID}.png"
  if [ "$OS" = "Darwin" ]; then
    rm -rf "/Applications/blay.me.app" "${HOME}/Applications/blay.me.app"
  else
    command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$DESKTOP_DIR" 2>/dev/null || true
    command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$ICON_BASE" 2>/dev/null || true
  fi
  info "Selesai! Binary & launcher blay.me sudah dihapus."
  echo "Catatan: data lokal (database/backup) tidak ikut dihapus otomatis."
  if [ "$OS" = "Darwin" ]; then
    echo "Jika ingin menghapus data lokal juga: rm -rf \"$HOME/Library/Application Support/${APP_ID}\""
  else
    echo "Jika ingin menghapus data lokal juga: rm -rf \"$HOME/.local/share/${APP_ID}\""
  fi
  exit 0
fi

# Try prebuilt AppImage on Linux x86_64 when running in default auto mode
try_prebuilt_linux() {
  [ "$OS" = "Linux" ] || return 1
  [ "$ARCH" = "x86_64" ] || return 1
  command -v curl >/dev/null 2>&1 || return 1

  local api_url="https://api.github.com/repos/${REPO_OWNER}/${REPO_NAME}/releases/latest"
  local release_json
  release_json="$(curl -fsSL "$api_url" 2>/dev/null)" || return 1

  local download_url
  download_url="$(printf '%s' "$release_json" | grep -oE 'https://github\.com/[^"]+\.AppImage' | head -n 1 || true)"
  [ -n "$download_url" ] || return 1

  info "Menemukan rilis siap pakai: $download_url"
  mkdir -p "$INSTALL_BIN_DIR"
  curl -fL "$download_url" -o "$INSTALL_BIN"
  chmod +x "$INSTALL_BIN"
  return 0
}

install_linux_desktop_integration() {
  local src_root="$1"
  mkdir -p "$DESKTOP_DIR"
  if [ -d "$src_root/src-tauri/icons" ]; then
    for pair in "32:32x32.png" "128:128x128.png" "256:128x128@2x.png"; do
      local sz="${pair%%:*}"
      local fname="${pair#*:}"
      if [ -f "$src_root/src-tauri/icons/$fname" ]; then
        install -Dm644 "$src_root/src-tauri/icons/$fname" \
          "${ICON_BASE}/${sz}x${sz}/apps/${APP_ID}.png"
      fi
    done
  fi

  cat > "$DESKTOP_FILE" <<EOF
[Desktop Entry]
Name=blay.me
Comment=Your laptop. Your rhythm. Local-first 3D desktop companion.
Exec=${INSTALL_BIN}
Icon=${APP_ID}
Terminal=false
Type=Application
Categories=Utility;System;Monitor;
StartupWMClass=blay-me
Keywords=monitor;cpu;ram;wellbeing;widget;companion;
EOF

  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$DESKTOP_DIR" 2>/dev/null || true
  command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$ICON_BASE" 2>/dev/null || true

  # Help GNOME users get the native Top Bar live indicator out of the box
  if [ "${XDG_CURRENT_DESKTOP:-}" = "GNOME" ] || echo "${XDG_CURRENT_DESKTOP:-}" | grep -qi gnome; then
    if command -v gnome-extensions >/dev/null 2>&1; then
      for ext in "ubuntu-appindicators@ubuntu.com" "appindicatorsupport@rgcjonas.gmail.com"; do
        if gnome-extensions list 2>/dev/null | grep -qx "$ext"; then
          if ! gnome-extensions list --enabled 2>/dev/null | grep -qx "$ext"; then
            info "Mengaktifkan GNOME extension $ext agar live Top Bar muncul..."
            gnome-extensions enable "$ext" 2>/dev/null || true
          fi
          break
        fi
      done
    fi
  fi
}

check_build_prereqs() {
  local missing=()
  command -v node >/dev/null 2>&1 || missing+=("node (v22+)")
  command -v npm >/dev/null 2>&1 || missing+=("npm")
  command -v cargo >/dev/null 2>&1 || missing+=("rust/cargo (1.92+)")

  if [ "${#missing[@]}" -gt 0 ]; then
    err "Prasyarat build belum terpasang: ${missing[*]}"
    echo ""
    echo "Pasang dulu:"
    echo "  - Node.js 22+: https://nodejs.org/"
    echo "  - Rust:        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    if [ "$OS" = "Linux" ]; then
      echo "  - Library Tauri (Ubuntu/Debian):"
      echo "    sudo apt-get update && sudo apt-get install -y libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev libgtk-3-dev build-essential"
    fi
    exit 1
  fi
}

resolve_source_dir() {
  if [ -f "./src-tauri/Cargo.toml" ] && [ -f "./package.json" ]; then
    pwd
    return 0
  fi
  local tmp_dir
  tmp_dir="$(mktemp -d)"
  info "Mengkloning ${REPO_HTTPS} ke folder sementara..."
  git clone --depth 1 "$REPO_HTTPS" "$tmp_dir/blay.me"
  echo "$tmp_dir/blay.me"
}

if [ "$MODE" = "auto" ] && try_prebuilt_linux; then
  install_linux_desktop_integration "."
  info "blay.me berhasil dipasang di ${INSTALL_BIN}!"
else
  check_build_prereqs
  SRC_DIR="$(resolve_source_dir)"
  info "Membangun blay.me (mode release produksi) di ${SRC_DIR}..."
  cd "$SRC_DIR"

  if [ ! -d node_modules ]; then
    npm ci
  fi
  npm run build

  if [ "$OS" = "Darwin" ]; then
    info "Membuat bundle aplikasi macOS (.app)..."
    npm run tauri build -- --bundles app
    APP_BUNDLE="${SRC_DIR}/target/release/bundle/macos/blay.me.app"
    TARGET_APP="/Applications/blay.me.app"
    if [ ! -w "/Applications" ]; then
      mkdir -p "${HOME}/Applications"
      TARGET_APP="${HOME}/Applications/blay.me.app"
    fi
    rm -rf "$TARGET_APP"
    cp -R "$APP_BUNDLE" "$TARGET_APP"
    info "blay.me berhasil dipasang di ${TARGET_APP}!"
    echo "Jalankan dari Spotlight / Launchpad atau: open \"${TARGET_APP}\""
    exit 0
  fi

  cargo build --release --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
  pkill -x "$BIN_NAME" 2>/dev/null || true
  install -Dm755 "${SRC_DIR}/target/release/blay-desktop" "$INSTALL_BIN"
  install_linux_desktop_integration "$SRC_DIR"
  info "blay.me berhasil dibangun dan dipasang di ${INSTALL_BIN}!"
fi

if ! echo ":$PATH:" | grep -q ":${INSTALL_BIN_DIR}:"; then
  warn "${INSTALL_BIN_DIR} belum ada di PATH kamu."
  echo "Tambahkan baris ini ke ~/.bashrc atau ~/.zshrc:"
  echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
fi

echo ""
info "Siap dipakai! Jalankan 'blay-me' dari terminal atau buka 'blay.me' dari menu Aplikasi."

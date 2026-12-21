<#
.SYNOPSIS
  1-command installer & uninstaller for blay.me on Windows 10/11.

.EXAMPLE
  irm https://raw.githubusercontent.com/rifjan29/blay.me/main/scripts/install.ps1 | iex
  .\scripts\install.ps1 -FromSource
  .\scripts\install.ps1 -Uninstall
#>
param(
  [switch]$FromSource,
  [switch]$Uninstall
)

$ErrorActionPreference = "Stop"

$RepoOwner = "rifjan29"
$RepoName  = "blay.me"
$RepoUrl   = "https://github.com/$RepoOwner/$RepoName.git"
$InstallDir = Join-Path $env:LOCALAPPDATA "blay.me"
$ExePath    = Join-Path $InstallDir "blay-me.exe"
$StartMenu  = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\blay.me.lnk"

function Write-Step($msg) { Write-Host "==> $msg" -ForegroundColor Green }
function Write-Warn($msg) { Write-Host "[!] $msg" -ForegroundColor Yellow }

if ($Uninstall) {
  Write-Step "Menghapus instalasi blay.me..."
  Get-Process -Name "blay-me","blay-desktop" -ErrorAction SilentlyContinue | Stop-Process -Force
  Remove-Item -Path $StartMenu -Force -ErrorAction SilentlyContinue
  Remove-Item -Path $InstallDir -Recurse -Force -ErrorAction SilentlyContinue
  Write-Step "Selesai! Binary & shortcut blay.me sudah dihapus."
  Write-Host "Data lokal masih aman di: $env:APPDATA\me.blay.desktop"
  exit 0
}

if (-not $FromSource) {
  try {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$RepoOwner/$RepoName/releases/latest" -TimeoutSec 10
    $asset = $release.assets | Where-Object { $_.name -match '\.(msi|exe)$' } | Select-Object -First 1
    if ($asset) {
      $tmpFile = Join-Path $env:TEMP $asset.name
      Write-Step "Mengunduh installer resmi $($asset.name)..."
      Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tmpFile
      Write-Step "Menjalankan installer..."
      Start-Process -FilePath $tmpFile -Wait
      Write-Step "Instalasi selesai! Buka blay.me dari Start Menu."
      exit 0
    }
  } catch {
    Write-Warn "Belum ada installer prebuilt di GitHub Releases; beralih ke build dari source."
  }
}

foreach ($cmd in @("node", "npm", "cargo")) {
  if (-not (Get-Command $cmd -ErrorAction SilentlyContinue)) {
    throw "Prasyarat '$cmd' belum terpasang. Pasang Node.js 22+ (https://nodejs.org) dan Rust (https://rustup.rs) beserta MSVC Build Tools."
  }
}

$srcDir = (Get-Location).Path
$tempClone = $null
if (-not (Test-Path (Join-Path $srcDir "src-tauri\Cargo.toml"))) {
  $tempClone = Join-Path $env:TEMP ("blay-me-build-" + [guid]::NewGuid().ToString("N"))
  Write-Step "Mengkloning $RepoUrl..."
  git clone --depth 1 $RepoUrl $tempClone
  $srcDir = $tempClone
}

try {
  Push-Location $srcDir
  if (-not (Test-Path "node_modules")) {
    Write-Step "Memasang dependensi frontend..."
    npm ci
  }
  Write-Step "Membangun frontend produksi..."
  npm run build

  Write-Step "Membangun binary release Rust (custom-protocol)..."
  cargo build --release --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol

  Get-Process -Name "blay-me","blay-desktop" -ErrorAction SilentlyContinue | Stop-Process -Force
  New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
  Copy-Item -Path (Join-Path $srcDir "target\release\blay-desktop.exe") -Destination $ExePath -Force

  # Create Start Menu shortcut
  $ws = New-Object -ComObject WScript.Shell
  $shortcut = $ws.CreateShortcut($StartMenu)
  $shortcut.TargetPath = $ExePath
  $shortcut.WorkingDirectory = $InstallDir
  $shortcut.Description = "blay.me — Your laptop. Your rhythm."
  $shortcut.Save()

  Write-Step "blay.me berhasil dipasang di $ExePath dan ditambahkan ke Start Menu!"
  Write-Host "Jalankan langsung dari Start Menu atau: & `"$ExePath`""
} finally {
  Pop-Location
  if ($tempClone -and (Test-Path $tempClone)) {
    Remove-Item -Path $tempClone -Recurse -Force -ErrorAction SilentlyContinue
  }
}

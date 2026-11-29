# Builds a portable Windows zip into dist/ (Hermes_Bot-<version>-<arch>-windows.zip)
# and leaves the unpacked app in windows-dist/.
# Needs Rust with the MSVC toolchain (Visual Studio Build Tools, "Desktop development with C++").
$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

if ($env:OS -ne 'Windows_NT') {
    Write-Error 'bin/build-for-windows.ps1: must run on Windows'
}

$Version = $env:VERSION
if (-not $Version) {
    $match = Select-String -Path Cargo.toml -Pattern '^version = "(.*)"' | Select-Object -First 1
    if ($match) { $Version = $match.Matches[0].Groups[1].Value }
}
if (-not $Version) {
    Write-Error 'bin/build-for-windows.ps1: set VERSION or add version to Cargo.toml'
}

$Arch = switch ($env:PROCESSOR_ARCHITECTURE) {
    'AMD64' { 'x86_64' }
    'ARM64' { 'aarch64' }
    default { Write-Error "bin/build-for-windows.ps1: unsupported architecture $($env:PROCESSOR_ARCHITECTURE)" }
}

cargo build --release --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$Dist = Join-Path $Root 'windows-dist'
$App = Join-Path $Dist 'Hermes Bot'
if (Test-Path $Dist) { Remove-Item -Recurse -Force $Dist }
New-Item -ItemType Directory -Force $App | Out-Null

$TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Root 'target' }
Copy-Item (Join-Path $TargetDir 'release\hermes-bot.exe') $App
Copy-Item (Join-Path $Root 'LICENSE') $App
Copy-Item (Join-Path $Root 'README.md') $App

$OutDir = Join-Path $Root 'dist'
New-Item -ItemType Directory -Force $OutDir | Out-Null
$Zip = Join-Path $OutDir "Hermes_Bot-$Version-$Arch-windows.zip"
if (Test-Path $Zip) { Remove-Item -Force $Zip }
Compress-Archive -Path $App -DestinationPath $Zip

Write-Host "Built $App\hermes-bot.exe"
Write-Host "Built $Zip"

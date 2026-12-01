# Builds a portable ZIP distribution of Ledger for Windows.
#
# Usage (from repo root):
#   pwsh -File packaging/windows/package.ps1
#   pwsh -File packaging/windows/package.ps1 -Target x86_64-pc-windows-msvc -Version 0.2.0
#   pwsh -File packaging/windows/package.ps1 -SkipBuild
#
# Output:
#   dist/ledger-<version>-<target>.zip
#   dist/ledger-<version>-<target>.zip.sha256
param(
    [string]$Target = "",
    [string]$Version = "",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$Root = (& git rev-parse --show-toplevel 2>$null)
if (-not $Root) {
    $Root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
}
Set-Location $Root

if (-not $Version) {
    $match = Select-String -Path "Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"' |
        Select-Object -First 1
    if (-not $match) { throw "could not read version from Cargo.toml" }
    $Version = $match.Matches[0].Groups[1].Value
}

if (-not $Target) {
    $Target = (& rustc -vV 2>$null | Select-String '^host: ' | ForEach-Object {
        $_.Line.Substring(6).Trim()
    })
    if (-not $Target) { $Target = "x86_64-pc-windows-msvc" }
}
$Target = $Target.Trim()

if (-not $SkipBuild) {
    Write-Host "Building ledger $Version for $Target"
    & cargo build --release --locked --target $Target
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
}

$exe = Join-Path $Root "target\$Target\release\ledger.exe"
if (-not (Test-Path $exe)) { throw "build output not found: $exe" }

$arch = ($Target -split '-')[0]
$stageName = "ledger-$Version-windows-$arch"
$stage = Join-Path $Root "dist\$stageName"
$zip = Join-Path $Root "dist\$stageName.zip"

if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
if (Test-Path $zip) { Remove-Item -Force $zip }
if (Test-Path "$zip.sha256") { Remove-Item -Force "$zip.sha256" }
New-Item -ItemType Directory -Force -Path $stage | Out-Null

Copy-Item $exe (Join-Path $stage "ledger.exe")

if ($env:WINDOWS_CERTIFICATE_PFX) {
    $signtool = Get-Command signtool.exe -ErrorAction SilentlyContinue
    if (-not $signtool) { throw "signtool.exe was not found; install the Windows SDK" }
    $pfx = Join-Path ([IO.Path]::GetTempPath()) "ledger-signing.pfx"
    [IO.File]::WriteAllBytes(
        $pfx,
        [Convert]::FromBase64String($env:WINDOWS_CERTIFICATE_PFX)
    )
    & $signtool.Source sign /f $pfx `
        /p $env:WINDOWS_CERTIFICATE_PASSWORD `
        /fd SHA256 /tr "http://timestamp.digicert.com" /td SHA256 `
        (Join-Path $stage "ledger.exe")
    if ($LASTEXITCODE -ne 0) { throw "signtool failed" }
    Remove-Item -Force $pfx
}

Copy-Item "README.md" (Join-Path $stage "README.md")
Copy-Item "LICENSE" (Join-Path $stage "LICENSE")
if (Test-Path "packaging\ledger.ico") {
    Copy-Item "packaging\ledger.ico" (Join-Path $stage "ledger.ico")
}

@"
Ledger for Windows
==================

Version: $Version
Target:  $Target

Run  ledger.exe  to start the application. The build is portable: no
installer or administrator rights are required.

Data (SQLite database and PDF exports) is stored under:

    %APPDATA%\ledger\Ledger\data

To use a custom icon for a shortcut, point it at ledger.ico.
"@ | Set-Content -Encoding ASCII (Join-Path $stage "README.txt")

Compress-Archive -Path $stage -DestinationPath $zip -CompressionLevel Optimal

$hash = (Get-FileHash -Algorithm SHA256 -Path $zip).Hash.ToLowerInvariant()
"$hash  $stageName.zip" | Set-Content -Encoding ASCII "$zip.sha256"

Write-Host "Packaged: $zip"
Write-Host "Checksum: $zip.sha256"

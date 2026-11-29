# Builds a portable ZIP distribution of Ledger for Windows.
#
# Usage (from repo root):
#   pwsh -File packaging/windows/package.ps1            # native host target
#   pwsh -File packaging/windows/package.ps1 -Target x86_64-pc-windows-gnu
#
# Output: dist/ledger-windows-<triple>.zip
param(
    [string]$Target = ""
)

$ErrorActionPreference = "Stop"

if ($Target -eq "") {
    $Target = & rustc --print host-triple 2>$null
    if (-not $Target) { $Target = "x86_64-pc-windows-gnu" }
}
$Target = $Target.Trim()

Write-Host "Building ledger for target: $Target"
& cargo build --release --target $Target
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$stage = Join-Path $PWD "dist\ledger-windows"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path $stage | Out-Null

Copy-Item "target\$Target\release\ledger.exe" $stage

@"
Ledger for Windows
==================

Run  ledger.exe  to start the application.

Data (SQLite database, exports) is stored under:
    %APPDATA%\com\ledger\Ledger

The build you are running is: $Target
Built on: $(Get-Date -Format o)
"@ | Set-Content -Encoding ASCII "$stage\README.txt"

$zip = "dist\ledger-windows.zip"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive -Path "$stage\*" -DestinationPath $zip

Write-Host "Packaged: $zip"
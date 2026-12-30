# Makes a complete package in github-release: the exe with everything it needs beside it.
# An exe alone stops with "gdeflate-unavailable" or "storage-unavailable".
#   Pack-Release.ps1 -Name Zen4 -Exe enginehook-rr-zen4.exe
param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][string]$Exe)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$from = Join-Path $root 'EngineHook'
$text = Join-Path $root 'package-files'
$source = Join-Path $root 'enginehook source'
$folder = "Engine-Hook-Enhanced-$Name"
$work = Join-Path $env:TEMP "eh-pack-$PID"
$to = Join-Path $work $folder
$files = 'dstorage.dll', 'dstoragecore.dll', 'amd_fidelityfx_loader_dx12.dll', 'amd_fidelityfx_upscaler_dx12.dll',
    'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll', 'D3D12\D3D12Core.dll', 'pipelines.list',
    'enginehook.example.toml', 'xinput1_4.dll', 'licenses\D3D12\LICENSE.txt', 'licenses\DirectStorage\LICENSE.txt',
    'licenses\DirectStorage\NOTICES.txt', 'licenses\FidelityFX\license.md', 'licenses\VisualC\LICENSE.txt', 'licenses\rust-crates.txt'
if (-not (Test-Path -LiteralPath (Join-Path $from 'mods'))) {
    throw 'EngineHook\mods is missing. Copy xinput1_4.dll and the mods folder from EngineHook-RR V1.0 into EngineHook before packing.'
}
try {
    foreach ($file in $files) {
        $target = Join-Path $to $file
        New-Item -ItemType Directory -Force (Split-Path $target) | Out-Null
        Copy-Item -LiteralPath (Join-Path $from $file) $target
    }
    # ViceHook's xinput1_4.dll loader and the ready-to-use mods folder (ViceHook, Kerosene, DLC/account plugins)
    # come unchanged from the EngineHook-RR V1.0 package. They are not in the source repository.
    # Logs written by running the game are left out of the package.
    Copy-Item -LiteralPath (Join-Path $from 'mods') (Join-Path $to 'mods') -Recurse
    Get-ChildItem -LiteralPath (Join-Path $to 'mods') -Recurse -File -Filter '*.log' | Remove-Item -Force
    New-Item -ItemType Directory -Force (Join-Path $to 'licenses\EngineHook') | Out-Null
    foreach ($file in 'LICENSE', 'NOTICE', 'THIRD-PARTY-NOTICES.txt') {
        Copy-Item -LiteralPath (Join-Path $source $file) (Join-Path $to "licenses\EngineHook\$file")
    }
    Copy-Item (Join-Path $source 'LICENSE'), (Join-Path $source 'NOTICE') $to
    foreach ($file in 'GET-FILES.cmd', 'Start-RR.cmd') { Copy-Item -LiteralPath (Join-Path $text $file) $to }
    Copy-Item -LiteralPath (Join-Path $text "README-$Name.txt") (Join-Path $to 'README.txt')
    Copy-Item -LiteralPath (Join-Path $from $Exe) (Join-Path $to 'enginehook.exe')
    $out = Join-Path $root 'github-release'
    New-Item -ItemType Directory -Force $out | Out-Null
    Compress-Archive -Force -Path $to -DestinationPath (Join-Path $out "$folder.zip")
    Write-Host "Made github-release\$folder.zip"
} finally {
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
}

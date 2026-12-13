# Rassemble les fichiers publiés d'un build Windows (WCL-038) : l'installeur NSIS et l'archive
# portable, sous les noms qu'ils auront dans la release. GitHub remplace les espaces des noms de
# fichiers par des points : les noms le font d'avance, pour que SHA256SUMS.txt (WCL-041) donne les
# noms publiés. À lancer après le build en deux temps du workflow Build Windows (`tauri build
# --no-bundle`, puis `tauri bundle`), ou après `npm run tauri build`.
#
#   ./scripts/windows-artifacts.ps1 [-Out artifacts]

param([string]$Out = 'artifacts')

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$version = (Get-Content (Join-Path $root 'apps/desktop/src-tauri/tauri.conf.json') -Raw | ConvertFrom-Json).version
$product = 'Wildya CPS Limiter'
$published = $product -replace ' ', '.'

$setup = Join-Path $root "target/release/bundle/nsis/${product}_${version}_x64-setup.exe"
$exe = Join-Path $root 'target/release/wcl-desktop.exe'
foreach ($file in $setup, $exe) {
    if (-not (Test-Path $file)) { throw "Fichier absent : $file. Lancer d'abord npm run tauri build." }
}

New-Item -ItemType Directory -Force $Out | Out-Null
Get-ChildItem $Out -File | Remove-Item

Copy-Item $setup (Join-Path $Out "${published}_${version}_x64-setup.exe")
# Signature minisign de la mise à jour, écrite par le build quand la release la demande.
if (Test-Path "$setup.sig") {
    Copy-Item "$setup.sig" (Join-Path $Out "${published}_${version}_x64-setup.exe.sig")
}

# Archive portable : l'exécutable seul, sous le nom du produit. Les réglages restent dans
# %APPDATA%\Wildya\CPS Limiter, comme avec l'installeur ; WebView2 doit être présent (Windows 11
# l'inclut, l'installeur le télécharge au besoin).
$stage = Join-Path ([IO.Path]::GetTempPath()) "wcl-portable-$PID"
New-Item -ItemType Directory -Force $stage | Out-Null
try {
    Copy-Item $exe (Join-Path $stage "$product.exe")
    Compress-Archive -Path (Join-Path $stage '*') -DestinationPath (Join-Path $Out "${published}_${version}_x64-portable.zip") -Force
} finally {
    Remove-Item -Recurse -Force $stage
}

Get-ChildItem $Out -File | ForEach-Object { '{0}  {1:N0} octets' -f $_.Name, $_.Length }

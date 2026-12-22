# Installe l'installeur NSIS en silence, le vérifie, puis le désinstalle (WCL-038).
# Réservé à la CI : il écrit et retire la valeur de démarrage avec Windows et des réglages de
# test, qui écraseraient ceux d'un joueur.
#
#   ./scripts/installer-smoke.ps1 -Setup artifacts/Wildya.CPS.Limiter_x.y.z_x64-setup.exe

param([Parameter(Mandatory)][string]$Setup)

$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Réservé à la CI : ce script touche la clé Run et les réglages de la session.' }

$product = 'Wildya CPS Limiter'
$version = (Get-Content (Join-Path (Split-Path $PSScriptRoot -Parent) 'apps/desktop/src-tauri/tauri.conf.json') -Raw | ConvertFrom-Json).version
$uninstallKeys = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$settings = Join-Path $env:APPDATA 'Wildya\CPS Limiter'

function Find-Entry {
    Get-ChildItem $uninstallKeys -ErrorAction SilentlyContinue |
        Get-ItemProperty | Where-Object { $_.DisplayName -eq $product }
}
function Find-Shortcuts {
    $menu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
    @(Get-ChildItem $menu -Recurse -Filter "$product.lnk" -ErrorAction SilentlyContinue) +
    @(Get-ChildItem ([Environment]::GetFolderPath('Desktop')) -Filter "$product.lnk" -ErrorAction SilentlyContinue)
}
function Install-Silently {
    $p = Start-Process (Resolve-Path $Setup) -ArgumentList '/S' -Wait -PassThru
    Assert-That ($p.ExitCode -eq 0) "installation silencieuse terminée (code $($p.ExitCode))"
}
# L'uninstaller NSIS se relance depuis un dossier temporaire et rend la main tout de suite :
# on attend que son entrée disparaisse.
function Uninstall-Silently([string[]]$Arguments) {
    Start-Process (Find-Entry).UninstallString.Trim('"') -ArgumentList $Arguments -Wait
    $deadline = (Get-Date).AddSeconds(60)
    while ((Find-Entry) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
    Start-Sleep -Seconds 2
    Assert-That ($null -eq (Find-Entry)) "désinstallation ($($Arguments -join ' ')) : entrée retirée"
}
function Assert-That([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw "Échec : $Message" }
    "ok  $Message"
}

if (Find-Entry) { throw "$product est déjà installé sur ce runner." }

Install-Silently

$entry = Find-Entry
Assert-That ($null -ne $entry) 'entrée de désinstallation dans HKCU (installation par utilisateur)'
Assert-That ($entry.DisplayVersion -eq $version) "version $($entry.DisplayVersion) affichée, attendu $version"
Assert-That ($entry.Publisher -eq 'Wildya Network') "éditeur $($entry.Publisher)"
$location = $entry.InstallLocation.Trim('"')
Assert-That ($location.StartsWith($env:LOCALAPPDATA, [StringComparison]::OrdinalIgnoreCase)) "installé dans le profil, sans droits administrateur : $location"
$exe = Join-Path $location 'wcl-desktop.exe'
Assert-That (Test-Path $exe) "exécutable présent : $exe"
$info = (Get-Item $exe).VersionInfo
Assert-That ($info.ProductName -eq $product) "nom du produit dans l'exécutable : $($info.ProductName)"
$shortcuts = Find-Shortcuts
Assert-That ($shortcuts.Count -ge 1) "raccourcis : $($shortcuts.FullName -join ', ')"

# Ce que l'application écrit elle-même : démarrage avec Windows et réglages.
# Une session neuve n'a pas toujours la clé Run ; l'application la crée aussi au besoin.
if (-not (Test-Path $run)) { New-Item $run | Out-Null }
Set-ItemProperty $run $product "`"$exe`" --autostart"
New-Item -ItemType Directory -Force $settings | Out-Null
Set-Content (Join-Path $settings 'config.json') '{"limit": 15, "version": 1}'

Uninstall-Silently '/S'
Assert-That (-not (Test-Path $exe)) 'exécutable retiré'
Assert-That ((Find-Shortcuts).Count -eq 0) 'raccourcis retirés'
Assert-That ($null -eq (Get-ItemProperty $run -Name $product -ErrorAction SilentlyContinue)) 'démarrage avec Windows retiré'
# Sans « Supprimer les données de l'application », les réglages restent pour une réinstallation.
Assert-That (Test-Path (Join-Path $settings 'config.json')) 'réglages gardés par une désinstallation simple'

# Case « Supprimer les données de l'application » cochée (/DELETEAPPDATA en silencieux).
Install-Silently
Uninstall-Silently '/S', '/DELETEAPPDATA'
Assert-That (-not (Test-Path $settings)) 'réglages retirés avec les données de l''application'
Assert-That (-not (Test-Path (Split-Path $settings -Parent))) 'dossier Wildya vide retiré'
'Installation et désinstallation vérifiées.'

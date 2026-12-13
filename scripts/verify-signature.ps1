# Vérifie la signature Authenticode des fichiers publiés (WCL-039) : l'installeur et
# l'exécutable de l'archive portable. Une signature est acceptée si Windows la dit valide, si elle
# est intégrée au fichier, horodatée, et si l'éditeur est celui attendu.
#
# Sans -Required, un fichier non signé est seulement signalé (préversion, build de test) ; avec,
# il fait échouer le script. Un fichier signé mais refusé (modifié, certificat non reconnu) le
# fait toujours échouer.
#
#   ./scripts/verify-signature.ps1 -Dir artifacts [-Required] [-Publisher 'SignPath Foundation']
#
# L'éditeur est SignPath Foundation, qui signe gratuitement les projets open source : le
# certificat est à son nom, pas à celui de Wildya Network (docs/security/CODE_SIGNING.md).

param(
    [Parameter(Mandatory)][string]$Dir,
    [switch]$Required,
    [string]$Publisher = 'SignPath Foundation'
)

$ErrorActionPreference = 'Stop'

$setup = @(Get-ChildItem $Dir -Filter '*-setup.exe')
$zip = @(Get-ChildItem $Dir -Filter '*-portable.zip')
if ($setup.Count -ne 1 -or $zip.Count -ne 1) { throw "Attendu un installeur et une archive portable dans $Dir." }

$stage = Join-Path ([IO.Path]::GetTempPath()) "wcl-signature-$PID"
Expand-Archive $zip[0].FullName -DestinationPath $stage -Force
try {
    $files = @($setup[0].FullName) + @(Get-ChildItem $stage -Filter '*.exe' | ForEach-Object FullName)
    $unsigned = 0
    $refused = @()
    foreach ($file in $files) {
        $name = Split-Path $file -Leaf
        $signature = Get-AuthenticodeSignature $file
        if ($signature.Status -eq 'NotSigned') {
            $unsigned++
            "non signé  $name"
            continue
        }
        $subject = "$($signature.SignerCertificate.Subject)"
        $problems = @()
        if ($signature.Status -ne 'Valid') { $problems += "statut $($signature.Status)" }
        if ($signature.SignatureType -ne 'Authenticode') { $problems += "signature $($signature.SignatureType), pas intégrée" }
        if (-not $signature.TimeStamperCertificate) { $problems += 'pas d''horodatage' }
        if ($subject -notmatch [regex]::Escape($Publisher)) { $problems += "éditeur $subject" }
        if ($problems) {
            $refused += "$name : $($problems -join ', ')"
            "refusé     $name : $($problems -join ', ')"
        } else {
            "signé      $name : $subject"
        }
    }
} finally {
    Remove-Item -Recurse -Force $stage
}

if ($refused) { throw "Signatures refusées :`n- $($refused -join "`n- ")" }
if ($unsigned -gt 0 -and $Required) { throw "$unsigned fichier(s) sans signature : une version stable doit être signée." }
if ($unsigned -gt 0) { "$unsigned fichier(s) sans signature : accepté hors version stable." }

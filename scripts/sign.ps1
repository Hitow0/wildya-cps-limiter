# Signe un fichier pour le build (WCL-039). Tauri l'appelle par `bundle.windows.signCommand`
# pour l'exécutable, l'installeur et le désinstalleur, quand la signature est activée.
#
# La commande du service de signature n'est pas dans le dépôt : elle vient de la variable
# WCL_SIGN_COMMAND, avec {file} à la place du fichier ; les identifiants du service viennent des
# secrets, en variables d'environnement. Exemple avec signtool et horodatage RFC 3161 :
#   signtool sign /fd sha256 /tr http://timestamp.exemple /td sha256 <options du service> {file}
#
#   ./scripts/sign.ps1 <fichier>

param([Parameter(Mandatory)][string]$File)

$ErrorActionPreference = 'Stop'
if (-not $env:WCL_SIGN_COMMAND) { throw 'Signature demandée sans WCL_SIGN_COMMAND.' }
if (-not (Test-Path $File)) { throw "Fichier à signer absent : $File" }

$command = $env:WCL_SIGN_COMMAND.Replace('{file}', "`"$File`"")
"Signature de $(Split-Path $File -Leaf)"
& cmd.exe /d /s /c $command
if ($LASTEXITCODE -ne 0) { throw "La commande de signature a échoué (code $LASTEXITCODE)." }

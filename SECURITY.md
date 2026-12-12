# Politique de sécurité

## Signaler une vulnérabilité

N'ouvre pas d'issue pour une faille. Signale-la par ticket privé sur le Discord officiel de Wildya Network. Si le dépôt devient public, le signalement privé de GitHub (**Security › Report a vulnerability**) sera activé et deviendra le canal principal.

Indique la version, les étapes pour reproduire et l'impact. Un accusé de réception est envoyé sous 72 heures.

## Versions suivies

| Version | Correctifs de sécurité |
| --- | --- |
| Aucune version publiée | — |

Après la v1.0.0, seule la dernière version mineure reçoit des correctifs.

## Vérifier un binaire

Chaque release fournira un installeur et une archive signés (Authenticode, éditeur Wildya Network) et un fichier `SHA256SUMS.txt`. Avant de lancer un binaire, vérifie sa signature et sa somme :

```powershell
Get-AuthenticodeSignature .\Wildya.CPS.Limiter_x64-setup.exe
Get-FileHash .\Wildya.CPS.Limiter_x64-setup.exe -Algorithm SHA256
```

La politique complète (permissions, surface d'attaque, confidentialité, signature) est dans [docs/security/SECURITY.md](docs/security/SECURITY.md).

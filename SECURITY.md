# Politique de sécurité

## Signaler une vulnérabilité

N'ouvre pas d'issue pour une faille. Signale-la en privé dans l'onglet **Security › Report a vulnerability** de ce dépôt, ou par ticket privé sur le Discord officiel de Wildya Network.

Indique la version, les étapes pour reproduire et l'impact. Un accusé de réception est envoyé sous 72 heures.

## Versions suivies

| Version | Correctifs de sécurité |
| --- | --- |
| Aucune version publiée | — |

Après la v1.0.0, seule la dernière version mineure reçoit des correctifs.

## Vérifier un binaire

Chaque release fournit les fichiers de chaque système et `SHA256SUMS.txt`. Ils ne sont pas signés auprès de Microsoft ni d'Apple ([pourquoi](README.md#signature)). Avant de lancer un binaire, compare sa somme à celle de `SHA256SUMS.txt` :

```powershell
Get-FileHash .\Wildya.CPS.Limiter_x64-setup.exe -Algorithm SHA256
```

Sous Linux et macOS : [INSTALLATION.md](docs/user/INSTALLATION.md#vérifier-le-téléchargement).

La politique complète (permissions, surface d'attaque, confidentialité, signature) est dans [docs/security/SECURITY.md](docs/security/SECURITY.md).

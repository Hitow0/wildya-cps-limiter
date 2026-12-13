# Installer Wildya CPS Limiter

Pour Windows 10 et 11, 64 bits. Le limiteur garde tes clics sous ta limite dans Minecraft 1.8.9 et 1.7.10 ; il n'envoie aucun clic de lui-même.

## Télécharger

Dans l'onglet **Releases** du dépôt, ouvre la dernière version et télécharge :

| Fichier | Pour qui |
| --- | --- |
| `Wildya.CPS.Limiter_x.y.z_x64-setup.exe` | La plupart des joueurs : installeur, avec raccourci et désinstallation propre |
| `Wildya.CPS.Limiter_x.y.z_x64-portable.zip` | Sans installation : l'exécutable seul, à lancer depuis le dossier de ton choix |
| `SHA256SUMS.txt` | Pour vérifier les deux fichiers ci-dessus |

Un seul fichier suffit : l'installeur, ou l'archive si tu ne veux rien installer. `latest.json` et le fichier `.sig` servent à la mise à jour automatique : l'application les lit seule, ne les télécharge pas.

Les versions marquées *Pre-release* (`-beta`, `-rc`) sont des versions de test.

## Vérifier le téléchargement

`SHA256SUMS.txt` donne l'empreinte SHA-256 de chaque fichier de la version. Si l'empreinte de ton fichier est la même, il n'a été ni abîmé ni modifié depuis la publication.

Mets `SHA256SUMS.txt` dans le même dossier que le fichier téléchargé, ouvre PowerShell dans ce dossier (Maj + clic droit dans le dossier, « Ouvrir dans le terminal »), puis colle :

```powershell
Get-Content SHA256SUMS.txt | ForEach-Object { $hash, $name = $_ -split '\s+', 2; if (Test-Path $name) { '{0} : {1}' -f $name, $(if ((Get-FileHash $name -Algorithm SHA256).Hash -eq $hash) { 'OK' } else { 'DIFFÉRENT' }) } }
```

Chaque fichier présent doit afficher `OK`. Si un fichier affiche `DIFFÉRENT`, ne le lance pas : supprime-le et télécharge-le à nouveau depuis la page Releases.

Pour un seul fichier, `Get-FileHash .\Wildya.CPS.Limiter_x.y.z_x64-setup.exe` affiche son empreinte : elle doit être identique à celle de sa ligne dans `SHA256SUMS.txt` (majuscules et minuscules ne comptent pas).

## Installer

1. Lance `Wildya.CPS.Limiter_x.y.z_x64-setup.exe`. Aucun droit administrateur n'est demandé : l'application s'installe pour ton compte Windows seulement, dans `%LOCALAPPDATA%\Wildya CPS Limiter`.
2. Si WebView2 manque (rare sous Windows 10, toujours présent sous Windows 11), l'installeur le télécharge.
3. À la fin, l'installeur propose de lancer le limiteur. Quand tu fermes sa fenêtre, il continue de filtrer depuis la zone de notification, près de l'horloge ; « Quitter », dans le menu de son icône, l'arrête.

Le limiteur n'a pas de signature Authenticode : il déclenche l'écran bleu de Windows SmartScreen, « Windows a protégé votre ordinateur ». Ne passe outre (« Informations complémentaires », puis « Exécuter quand même ») que si la vérification ci-dessus affiche `OK`.

## Version portable

Décompresse l'archive où tu veux et lance `Wildya CPS Limiter.exe`. Les réglages sont les mêmes qu'avec l'installeur, dans `%APPDATA%\Wildya\CPS Limiter`. WebView2 doit être présent : il l'est sous Windows 11.

## Mises à jour

Le limiteur regarde s'il existe une version plus récente au lancement, puis toutes les 6 heures, en lisant la dernière version publiée sur GitHub. Rien n'est envoyé. Tu peux couper cette vérification dans Paramètres, Général, « Rechercher les mises à jour », et vérifier à la main dans À propos.

Une nouvelle version est téléchargée en arrière-plan et sa signature vérifiée : un fichier modifié est refusé. Un bandeau « Mise à jour prête » apparaît. Elle s'installe quand tu quittes le limiteur, jamais pendant une partie, ou tout de suite avec « Redémarrer maintenant » : le limiteur se relance avec tes réglages.

La version portable ne se met pas à jour toute seule : le bandeau ouvre la page de la nouvelle version, télécharge-la et remplace l'ancien fichier.

## Désinstaller

Paramètres de Windows, Applications, Wildya CPS Limiter, Désinstaller. La désinstallation retire aussi le démarrage avec Windows. Coche « Supprimer les données de l'application » pour effacer aussi tes réglages ; sinon, ils restent pour une prochaine installation.

Pour la version portable, ferme le limiteur (clic droit sur son icône, « Quitter »), puis supprime son dossier, et `%APPDATA%\Wildya\CPS Limiter` si tu veux effacer tes réglages.

## En cas de problème

Voir le [guide de dépannage](../troubleshooting/TROUBLESHOOTING.md).

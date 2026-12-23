# Installer Wildya CPS Limiter

Pour Windows 10 et 11, Linux et macOS 11 ou plus récent. Le limiteur garde tes clics sous ta limite dans Minecraft ; il n'en envoie aucun de lui-même.

Sous Windows, il est testé en jeu sur la 1.8.9. **Sous Linux et macOS, il n'a pas encore été essayé en jeu** : dis-nous ce que ça donne.

## Télécharger

Dans l'onglet **Releases** du dépôt, ouvre la dernière version et télécharge le fichier de ton système. Un seul suffit.

| Système | Fichier |
| --- | --- |
| Windows | `Wildya.CPS.Limiter_x.y.z_x64-setup.exe` : installeur |
| Windows, sans installer | `Wildya.CPS.Limiter_x.y.z_x64-portable.zip` |
| Linux | `Wildya.CPS.Limiter_x.y.z_amd64.AppImage` : toutes distributions récentes |
| Debian, Ubuntu et dérivés | `Wildya.CPS.Limiter_x.y.z_amd64.deb` |
| macOS, Intel et Apple Silicon | `Wildya.CPS.Limiter_x.y.z_universal.dmg` |

`SHA256SUMS.txt` sert à vérifier ton fichier. `latest.json`, les fichiers `.sig` et `.app.tar.gz` servent à la mise à jour automatique : ne les télécharge pas.

Les versions marquées *Pre-release* (`-beta`, `-rc`) sont des versions de test.

## Vérifier le téléchargement

`SHA256SUMS.txt` donne l'empreinte SHA-256 de chaque fichier. Si l'empreinte du tien est la même, il n'a été ni abîmé ni modifié depuis la publication. Mets `SHA256SUMS.txt` dans le même dossier que le fichier téléchargé et ouvre un terminal dans ce dossier.

Windows (Maj + clic droit dans le dossier, « Ouvrir dans le terminal ») :

```powershell
Get-Content SHA256SUMS.txt | ForEach-Object { $hash, $name = $_ -split '\s+', 2; if (Test-Path $name) { '{0} : {1}' -f $name, $(if ((Get-FileHash $name -Algorithm SHA256).Hash -eq $hash) { 'OK' } else { 'DIFFÉRENT' }) } }
```

Linux :

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

macOS :

```bash
shasum -a 256 *.dmg && grep dmg SHA256SUMS.txt
```

Le fichier doit afficher `OK` ; sous macOS, les deux empreintes affichées doivent être identiques. Sinon, ne le lance pas : supprime-le et télécharge-le à nouveau depuis la page Releases.

## Windows

1. Lance l'installeur. Aucun droit administrateur n'est demandé : l'application s'installe pour ton compte, dans `%LOCALAPPDATA%\Wildya CPS Limiter`.
2. Si WebView2 manque (rare sous Windows 10, toujours présent sous Windows 11), l'installeur le télécharge.

Le limiteur n'a pas de signature Authenticode : Windows SmartScreen affiche « Windows a protégé votre ordinateur ». Ne passe outre (« Informations complémentaires », puis « Exécuter quand même ») que si la vérification ci-dessus affiche `OK`.

**Version portable.** Décompresse l'archive où tu veux et lance `Wildya CPS Limiter.exe`. Les réglages sont les mêmes qu'avec l'installeur.

## Linux

**AppImage.** Rends le fichier exécutable (clic droit, Propriétés, Permissions, ou `chmod +x`), puis lance-le.

**Paquet .deb.** `sudo apt install ./Wildya.CPS.Limiter_x.y.z_amd64.deb`, puis lance l'application depuis le menu.

Pour retirer un clic, le limiteur doit lire ta souris avant le bureau. Le paquet `.deb` installe cette autorisation. Avec l'AppImage, un bandeau « Autorise le limiteur » apparaît au premier lancement : clique « Autoriser » et tape ton mot de passe, une seule fois. Si rien ne change, débranche et rebranche ta souris, ou redémarre.

Ton système n'a pas `pkexec` ? Installe la règle à la main :

```bash
sudo curl -o /etc/udev/rules.d/70-wildya-cps-limiter.rules https://raw.githubusercontent.com/Hitow0/wildya-cps-limiter/main/crates/mouse-input/linux/70-wildya-cps-limiter.rules
sudo modprobe uinput
sudo udevadm control --reload
sudo udevadm trigger
```

Ce que cette règle autorise est décrit dans [SECURITY.md](../security/SECURITY.md#linux).

L'icône de la zone de notification dépend de ton bureau : GNOME demande l'extension AppIndicator. Sans elle, relance l'application pour rouvrir sa fenêtre.

## macOS

1. Ouvre le `.dmg` et glisse l'application dans Applications.
2. Au premier lancement, macOS refuse une application dont il ne connaît pas l'éditeur : elle n'est pas notariée. Après avoir vérifié l'empreinte, va dans Réglages Système, Confidentialité et sécurité, puis « Ouvrir quand même ».
3. Un bandeau demande l'autorisation : « Autoriser » ouvre la demande de macOS. Active Wildya CPS Limiter dans Réglages Système, Confidentialité et sécurité, Accessibilité.

Après une mise à jour, macOS peut redemander cette autorisation. Si l'interrupteur est déjà activé mais que rien n'est filtré, retire l'application de la liste avec « − », puis autorise-la à nouveau.

## Fermer et quitter

Quand tu fermes la fenêtre, le limiteur continue de filtrer depuis la zone de notification (la barre des menus sous macOS). « Quitter », dans le menu de son icône, l'arrête et rend la souris au système.

## Mises à jour

Le limiteur regarde s'il existe une version plus récente au lancement, puis toutes les 6 heures, en lisant la dernière version publiée sur GitHub. Rien n'est envoyé. Tu peux couper cette vérification dans les paramètres, « Chercher les mises à jour », ou vérifier à la main juste en dessous.

Avec l'installeur Windows, l'AppImage et l'application macOS, la nouvelle version est téléchargée en arrière-plan et sa signature vérifiée : un fichier modifié est refusé. Elle s'installe quand tu quittes le limiteur, jamais pendant une partie, ou tout de suite avec « Redémarrer ».

L'archive portable et le paquet `.deb` ne se remplacent pas tout seuls : le bandeau ouvre la page de la nouvelle version.

## Désinstaller

| Système | Comment | Réglages |
| --- | --- | --- |
| Windows | Paramètres, Applications, Wildya CPS Limiter, Désinstaller | Coche « Supprimer les données de l'application », ou supprime `%APPDATA%\Wildya\CPS Limiter` |
| Windows, portable | Quitte le limiteur, supprime son dossier | `%APPDATA%\Wildya\CPS Limiter` |
| Linux, `.deb` | `sudo apt remove wildya-cps-limiter` | `~/.config/wildya-cps-limiter` |
| Linux, AppImage | Quitte le limiteur, supprime le fichier, puis `sudo rm /etc/udev/rules.d/70-wildya-cps-limiter.rules` | `~/.config/wildya-cps-limiter` |
| macOS | Quitte le limiteur, mets l'application à la corbeille | `~/Library/Application Support/Wildya CPS Limiter` |

Décoche « Lancer au démarrage de l'ordinateur » avant de désinstaller sous Linux ou macOS. Sous Windows, la désinstallation s'en charge.

## En cas de problème

Voir le [guide de dépannage](../troubleshooting/TROUBLESHOOTING.md).

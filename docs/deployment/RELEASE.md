# Intégration continue et releases

> **État.** Contrôles des pull requests, audit des dépendances, build Windows, sommes, workflow de release et mise à jour automatique en place. La signature Authenticode est câblée, inactive tant que le signataire n'est pas choisi ([Signature](#signature)). La clé de mise à jour existe depuis le 13 décembre 2026 ([Clé de mise à jour](#clé-de-mise-à-jour)).

## Pipeline CI/CD

```mermaid
flowchart TB
  Dev["Branche feature/* ou fix/*"] -->|pull request| PR

  subgraph PR["Contrôles de chaque pull request"]
    direction LR
    direction TB
    Docs["docs<br/>markdownlint · liens"]
    Ver["versions<br/>même version partout"]
    Sec["secrets<br/>Gitleaks"]
    Audit["rust-deps · npm-deps<br/>cargo deny · npm audit"]
    Front["frontend<br/>npm ci · typecheck · lint · Vitest · build"]
    RustL["rust-linux<br/>fmt · clippy · tests cps-engine"]
    RustW["rust-windows<br/>clippy · tests workspace · types du contrat"]
    Build["build-windows<br/>installeur, archive portable,<br/>installation et désinstallation"]
  end

  PR -->|tous verts + revue| Merge["Squash and merge<br/>dans develop"]
  Merge --> Rel["Branche release/x.y.z"]
  Rel -->|PR vers main| Main["main"]
  Main -->|tag vX.Y.Z| Release["Workflow release<br/>voir ci-dessous"]
```

La recherche de secrets et l'audit des dépendances tournent aussi chaque semaine, même sans pull request.

| Job | Workflow | Système | Quand |
| --- | --- | --- | --- |
| `docs` | `ci` | Ubuntu | Chaque pull request et chaque push sur `develop` et `main` |
| `versions` | `ci` | Ubuntu | Idem (WCL-038) |
| `frontend` | `ci` | Ubuntu | Idem (WCL-010) |
| `rust-linux` | `ci` | Ubuntu | Idem (WCL-011) |
| `rust-windows` | `ci` | Windows | Idem (WCL-011, WCL-009, WCL-012) |
| `secrets`, `rust-deps`, `npm-deps` | `security` | Ubuntu | Idem, et chaque semaine (WCL-036) |
| `build-windows` | `build` | Windows | Pull request qui touche l'empaquetage, push sur `main`, à la demande, appelé par la release (WCL-038) |

Le dépôt est public depuis le 13 décembre 2026 : les minutes GitHub Actions des runners standard sont gratuites. Tant qu'il était privé, une minute Windows comptait double ; les jobs Linux portent tout ce qui ne dépend pas de Windows. Le job `rust-windows` compile Tauri : 10 min au premier passage sans cache (mesuré le 12 décembre 2026), d'où le cache Cargo sur les deux jobs Rust et le cache npm sur les jobs qui installent l'interface.

### Build Windows

Le workflow `build` construit en deux temps : l'exécutable (`npx tauri build --no-bundle -- --locked`), où [`scripts/patch-bundle-type.mjs`](../../scripts/patch-bundle-type.mjs) pose la marque de type de paquet que Tauri poserait, puis l'installeur (`npx tauri bundle --bundles nsis --no-binary-patching --no-sign`), qui reprend l'exécutable octet pour octet. En release, SignPath signe l'exécutable puis l'installeur entre ces étapes ([Signature](#signature)). Ensuite, [`scripts/windows-artifacts.ps1`](../../scripts/windows-artifacts.ps1) rassemble les fichiers publiés sous leurs noms de release, et [`scripts/installer-smoke.ps1`](../../scripts/installer-smoke.ps1) installe l'installeur en silence sur le runner, vérifie l'installation, puis désinstalle deux fois : une fois simplement, une fois avec la suppression des données. Les fichiers restent 30 jours dans les artefacts du run.

- **Installeur NSIS par utilisateur**, en français : installé dans `%LOCALAPPDATA%\Wildya CPS Limiter`, inscrit sous `HKCU`, sans droits administrateur. WebView2 est téléchargé au besoin.
- **Désinstallation** : retire aussi le démarrage avec Windows, que l'application écrit elle-même dans la clé Run. Avec « Supprimer les données de l'application », elle retire aussi `%APPDATA%\Wildya\CPS Limiter`. Une mise à jour ne touche à rien de cela. Crochets dans [`windows/hooks.nsh`](../../apps/desktop/src-tauri/windows/hooks.nsh).
- **Archive portable** : l'exécutable seul, renommé `Wildya CPS Limiter.exe`. Mêmes réglages que l'installeur, dans `%APPDATA%`. WebView2 doit être présent : Windows 11 l'inclut.
- **Sommes** : [`scripts/checksums.mjs`](../../scripts/checksums.mjs) écrit `SHA256SUMS.txt` au format de `sha256sum` (`write`) et le revérifie (`verify`). La vérification échoue sur une somme différente, un fichier absent ou un fichier non listé. Le build écrit les sommes ; la release les revérifie après le téléchargement des artefacts, puis sur les fichiers de la release publiée. Procédure des joueurs : [INSTALLATION.md](../user/INSTALLATION.md#vérifier-le-téléchargement).
- **Versions** : [`scripts/check-versions.mjs`](../../scripts/check-versions.mjs) compare `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, `package.json` et `package-lock.json`. Avec un tag en argument, il compare aussi le tag. Le job `versions` le lance sur chaque pull request.

En local, un seul temps suffit, sans signature : `npx tauri build -- --locked` dans `apps/desktop`, puis `./scripts/windows-artifacts.ps1`. Le test d'installation refuse de tourner hors de la CI : il écrit la valeur de démarrage et des réglages de test, qui écraseraient ceux du poste.

Dependabot propose chaque semaine les mises à jour des actions, des crates et des paquets npm, groupées (Tauri d'un bloc, outils de lint et de test ensemble, versions mineures ensemble), étiquetées `type:deps`.

## Versions

- [Semantic Versioning](https://semver.org/lang/fr/) : `MAJEUR.MINEUR.CORRECTIF`.
- Préversions : `1.0.0-beta.1`, `1.0.0-rc.1`. Publiées en *prerelease* GitHub, jamais proposées par la mise à jour automatique aux joueurs en version stable.
- La version est identique dans `Cargo.toml`, `tauri.conf.json` et `package.json` ; la CI de release échoue sinon.

## Processus de release

```mermaid
sequenceDiagram
  autonumber
  actor M as Mainteneur
  participant D as develop
  participant R as release/x.y.z
  participant Main as main
  participant CI as Workflow release
  participant S as SignPath
  participant GH as GitHub Releases

  M->>D: Toutes les PR du jalon fusionnées
  M->>R: Crée la branche, version et CHANGELOG
  M->>R: Banc physique (T1, T3, T6, T7)
  R->>Main: PR, revue, CI verte, merge commit
  M->>Main: Tag signé vX.Y.Z
  Main->>CI: Déclenche le workflow
  CI->>CI: Tag, versions, notes et branche vérifiés
  CI->>CI: Build Windows x64 (installeur NSIS + archive portable)
  CI->>S: Exécutable, puis installeur
  M->>S: Approuve chaque demande
  S-->>CI: Fichiers signés et horodatés
  CI->>CI: Vérifie les signatures, calcule SHA256SUMS.txt
  CI->>CI: Signe la mise à jour (minisign), la vérifie, écrit latest.json
  CI->>GH: Brouillon de release avec fichiers et notes
  M->>GH: Relit, publie (prerelease si -beta ou -rc)
  M->>D: Fusionne main dans develop
```

### Publier une version, pas à pas

Exemple avec `1.0.0-rc.1`, dans PowerShell, à la racine du dépôt. Une préversion peut partir de sa branche `release/*` ; une version stable part de `main`.

1. **Branche.** `git switch develop`, `git pull`, puis `git switch -c release/1.0.0-rc.1`.
2. **Version.** `node scripts/set-version.mjs 1.0.0-rc.1` change la version aux six emplacements et lance `check-versions.mjs`.
3. **CHANGELOG.** Renommer `## [Non publié]` en `## [1.0.0-rc.1] - AAAA-MM-JJ`, puis rouvrir une section `## [Non publié]` vide au-dessus. Les notes de la release sont tirées de cette section.
4. **Commit et PR.** `git commit -am "chore(release): 1.0.0-rc.1"`, `git push -u origin release/1.0.0-rc.1`, puis une PR vers `main`. La CI construit l'installeur et l'archive : les rejouer sur le banc physique (T1, T3, T6, T7) depuis les artefacts du build.
5. **Fusion.** Version stable : PR fusionnée dans `main` par un merge commit, puis `git switch main` et `git pull`. Préversion : la fusion peut attendre, le tag se pose sur la branche `release/*`.
6. **Tag.** `git tag -a v1.0.0-rc.1 -m "v1.0.0-rc.1"` (`-s` à la place de `-a` pour le signer, si une clé est configurée), puis `git push origin v1.0.0-rc.1`. Le workflow release démarre ; `gh run watch` suit son avancement.
7. **Vérification du brouillon.** `gh release download v1.0.0-rc.1 -D verif` (télécharger un brouillon demande `gh` connecté avec les droits d'écriture). Dans `verif`, comparer `Get-FileHash` à `SHA256SUMS.txt`, et pour une version stable lancer `Get-AuthenticodeSignature`. Installer, mettre à jour depuis la version précédente, désinstaller, sur une machine propre ([TESTING.md](../development/TESTING.md#avant-chaque-release)).
8. **Publication.** Relire les notes du brouillon sur GitHub, puis « Publish release ». Une préversion est déjà marquée *prerelease* : la mise à jour automatique ne la propose pas.
9. **Retour dans `develop`.** Fusionner `main`, ou la branche `release/*` d'une préversion, dans `develop`.

### Fichiers publiés

| Fichier | Contenu |
| --- | --- |
| `Wildya.CPS.Limiter_x.y.z_x64-setup.exe` | Installeur par utilisateur |
| `Wildya.CPS.Limiter_x.y.z_x64-portable.zip` | Exécutable seul, sans installation |
| `SHA256SUMS.txt` | Sommes SHA-256 de tous les fichiers ci-dessus |
| `Wildya.CPS.Limiter_x.y.z_x64-setup.exe.sig` | Signature minisign de l'installeur, vérifiée par l'application avant d'installer |
| `latest.json` | Manifeste de mise à jour : version, notes, adresse et signature de l'installeur |

### Workflow release

[`release.yml`](../../.github/workflows/release.yml), déclenché par un tag `vX.Y.Z` ou `vX.Y.Z-beta.N` / `-rc.N` :

1. **prepare** : le tag correspond à la version de tous les fichiers (`check-versions.mjs`), le CHANGELOG a une section pour elle, la clé publique de mise à jour est renseignée, et le commit est sur `main` (préversion : `main` ou `release/*`).
2. **build** : le workflow Build Windows, avec la signature Authenticode par SignPath si la variable `SIGNPATH_ORGANIZATION_ID` existe (obligatoire pour une version stable) et la signature de mise à jour (obligatoire).
3. **publish** : sommes du build revérifiées, signature de mise à jour vérifiée avec la clé publique du dépôt (`verify-update-signature.mjs`), `latest.json` écrit, sommes de tous les fichiers, puis **brouillon** de release, marqué *prerelease* pour une préversion. La page commence par le lien vers l'installeur et finit par le lien « Code signing policy », avec la mention de SignPath quand la version est signée. Le mainteneur relit et publie lui-même.

### Mise à jour automatique

- L'application lit `https://github.com/Hitow0/wildya-cps-limiter/releases/latest/download/latest.json` 30 s après le lancement, puis toutes les 6 h (préférence « Rechercher les mises à jour », activée par défaut), et sur « Vérifier les mises à jour » dans À propos. `latest` est la dernière release stable publiée : brouillons et préversions ne sont jamais proposés.
- Une version plus récente est téléchargée en arrière-plan, puis vérifiée par le plugin updater de Tauri : signature minisign par la clé publique de `tauri.conf.json` (`plugins.updater.pubkey`), version signée égale à la version annoncée (`requireSignedVersion`), version plus récente seulement.
- Jamais d'installation pendant une partie : elle a lieu quand le joueur quitte le limiteur (menu de la zone de notification, ou fermeture de la fenêtre si la réduction dans la zone de notification est coupée), ou sur « Redémarrer maintenant ». L'installeur passe en mode passif, sans question, et garde les réglages ; « Redémarrer maintenant » relance le limiteur avec sa fenêtre et les réglages en cours.
- Une copie portable n'est pas remplacée : le bandeau renvoie vers la page de la version.
- Le plugin laisse l'installeur téléchargé dans `%TEMP%` ; l'application le retire au lancement suivant, juste avant la première vérification.
- Vérifiée de bout en bout sur des builds locaux, avec installeur modifié, version annoncée fausse et copie portable : [TESTING.md](../development/TESTING.md#mise-à-jour-signée-wcl-040).
- Tant qu'aucune version stable n'est publiée, l'adresse `latest` ne mène à aucune release : la vérification répond « Vérification impossible ». La mise à jour automatique sert à partir de la v1.0.0.

### Clé de mise à jour

Clé actuelle : identifiant minisign `944D02CAA5D318E8`, créée le 13 décembre 2026. La changer rend impossible la mise à jour automatique des versions déjà installées : chaque joueur devrait réinstaller à la main.

Créée une fois par le mainteneur, sur son PC, jamais par la CI ni dans le dépôt :

1. `npx @tauri-apps/cli signer generate -w "$env:USERPROFILE\.tauri\wildya-cps-limiter.key"`, avec un mot de passe.
2. Clé privée et mot de passe sauvegardés hors du PC (gestionnaire de mots de passe). Perdus, plus aucune mise à jour automatique n'est possible : chaque joueur devrait réinstaller à la main.
3. Secrets : `TAURI_SIGNING_PRIVATE_KEY` reçoit le contenu du fichier `.key`, sans le coller à la main : `cmd /c "gh secret set TAURI_SIGNING_PRIVATE_KEY --repo Hitow0/wildya-cps-limiter < %USERPROFILE%\.tauri\wildya-cps-limiter.key"` (PowerShell 5.1 ajouterait un saut de ligne à un tube). `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` reçoit le mot de passe de l'étape 1, tapé à l'invite de `gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD --repo Hitow0/wildya-cps-limiter`.
4. Contenu du fichier `.key.pub` dans `plugins.updater.pubkey` de `tauri.conf.json` : publique, versionnée.
5. Vérification : une signature faite avec les deux secrets doit être acceptée par la clé publique versionnée. Faite le 13 décembre 2026 par un workflow jetable qui signe un fichier témoin (`tauri signer sign`) puis le vérifie ; le workflow release la refait sur chaque installeur publié.

### Secrets

Rangés dans les secrets et variables du dépôt. Un workflow lancé par la pull request d'un fork ne les reçoit pas, et seul le mainteneur pousse les tags. Les déplacer dans un environnement GitHub `release` protégé reste possible, mais c'est au mainteneur de le faire : la valeur d'un secret ne se relit pas.

| Secret ou variable | Usage |
| --- | --- |
| Variables `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG` | Organisation, projet et politique de signature SignPath ; la première active la signature |
| Secret `SIGNPATH_API_TOKEN` | Jeton API de l'utilisateur SignPath qui soumet les demandes |
| `TAURI_SIGNING_PRIVATE_KEY` et `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Signature des mises à jour (minisign) |

Aucun de ces secrets n'apparaît dans le dépôt, dans un journal ou dans un artefact.

## Correctif urgent

1. Branche `hotfix/x.y.z` depuis `main`.
2. Correctif et test, PR vers `main`, revue, CI verte.
3. Tag, release comme ci-dessus.
4. Fusion de `main` dans `develop`.

## Distribution aux joueurs

Décision du 13 décembre 2026 (Q8, avancée le même jour) : **ce dépôt est public depuis la v1.0.0-rc.1**, sous GPL-3.0 (Q5). Les joueurs téléchargent depuis ses GitHub Releases, et la mise à jour automatique lit `latest.json` sur la dernière release stable. Une préversion sert aux tests.

## Signature

Décision du 13 décembre 2026 (Q7, Q5) : signature Authenticode gratuite par **[SignPath Foundation](https://signpath.org)**, réservée aux projets open source, d'où la GPL-3.0. Le certificat est au nom de SignPath Foundation : c'est l'éditeur que Windows affiche. Une préversion peut sortir sans signature ; une version stable refuse de sortir sans (`require-signature`), et la v1.0.0 attend donc l'acceptation du projet. Page publique : [CODE_SIGNING.md](../security/CODE_SIGNING.md).

Fonctionnement, câblé dans [`build.yml`](../../.github/workflows/build.yml) :

- **Activation.** La release signe quand la variable `SIGNPATH_ORGANIZATION_ID` existe. S'il manque alors une autre variable ou le secret, le build s'arrête en les nommant.
- **Deux demandes.** L'exécutable part comme artefact du run, et l'action SignPath (épinglée par SHA) soumet la demande. SignPath vérifie que l'artefact vient de ce workflow, attend l'approbation manuelle, signe et horodate ; le run récupère le fichier signé. L'installeur, construit ensuite avec cet exécutable, suit le même chemin. Chaque demande attend une heure au plus.
- **Fichiers non signés.** Le désinstalleur et les modules NSIS, écrits pendant l'empaquetage de l'installeur.
- **Mise à jour.** Signée (minisign) après Authenticode, sur l'installeur final et avec sa version (`tauri signer sign --app-version`).
- **Vérification.** [`scripts/verify-signature.ps1`](../../scripts/verify-signature.ps1) contrôle l'installeur et l'exécutable de l'archive portable après chaque build. Une signature n'est acceptée que si Windows la dit valide, qu'elle est intégrée au fichier, horodatée et au nom de SignPath Foundation. Un fichier signé mais refusé fait toujours échouer le build. Un fichier non signé ne fait échouer que les versions stables.

### Candidature

Conditions de SignPath Foundation remplies le 13 décembre 2026 : licence GPL-3.0-only pour tout le projet, dépôt public, build automatisé depuis le dépôt, version déjà publiée (v1.0.0-rc.1), fonctions décrites sur la page de téléchargement, page « Code signing policy ». SignPath juge aussi la réputation du projet, sans critère chiffré, et décide seul ; aucun délai n'est annoncé.

**Envoyée le 13 décembre 2026**, en attente de la réponse de SignPath, par e-mail. Les étapes ci-dessous restent la marche à suivre pour une nouvelle candidature.

Le mainteneur, lui-même :

1. Active la double authentification sur son compte GitHub : SignPath l'exige de toute l'équipe, sur GitHub et sur SignPath.
2. Remplit le formulaire [signpath.org/apply](https://signpath.org/apply). Réponses prêtes, à adapter à ses champs :

   | Champ | Réponse |
   | --- | --- |
   | Projet | Wildya CPS Limiter |
   | Dépôt | `https://github.com/Hitow0/wildya-cps-limiter` |
   | Licence | GPL-3.0-only |
   | Téléchargement | `https://github.com/Hitow0/wildya-cps-limiter/releases` |
   | Code signing policy | `https://github.com/Hitow0/wildya-cps-limiter/blob/develop/docs/security/CODE_SIGNING.md` |
   | Build | GitHub Actions, workflow `release.yml` sur les tags `vX.Y.Z` |
   | Fichiers à signer | `wcl-desktop.exe` et l'installeur NSIS, deux fichiers PE |
   | Description | Windows tray app for players of the Wildya Network Minecraft server. It keeps the player's real mouse clicks under the server's clicks-per-second limit by dropping the excess ones; it never adds, delays or replays a click and does not touch the game. Rust and Tauri, built and released by GitHub Actions. |

### Activation, après acceptation

1. Dans SignPath : le projet `wildya-cps-limiter`, relié au système de build GitHub.com ; la configuration d'artefact ci-dessous ; une politique de signature de release avec approbation par le mainteneur. SignPath Foundation peut fixer ou corriger une partie de ces réglages.
2. `gh secret set SIGNPATH_API_TOKEN --repo Hitow0/wildya-cps-limiter`, avec le jeton API de l'utilisateur qui soumet, tapé à l'invite.
3. `gh variable set SIGNPATH_ORGANIZATION_ID --repo Hitow0/wildya-cps-limiter --body <identifiant>`, puis de même `SIGNPATH_PROJECT_SLUG` (`wildya-cps-limiter`) et `SIGNPATH_SIGNING_POLICY_SLUG` (le nom court de la politique).
4. Une préversion de test (`v1.0.0-rc.2`) : approuver les deux demandes dans SignPath, puis vérifier que l'étape « Signatures » du build affiche les deux fichiers « signé » au nom de SignPath Foundation.

Configuration d'artefact, la même pour les deux demandes (l'artefact GitHub est un zip qui contient un seul `.exe`). Brouillon, à valider dans l'éditeur de SignPath :

```xml
<?xml version="1.0" encoding="utf-8"?>
<artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
  <zip-file>
    <pe-file path="*.exe" product-name="Wildya CPS Limiter">
      <authenticode-sign />
    </pe-file>
  </zip-file>
</artifact-configuration>
```

L'exécutable et l'installeur portent déjà `Wildya CPS Limiter` comme nom de produit et la version de la release comme version de produit, ce que SignPath Foundation exige.

# Intégration continue et releases

> **État.** Contrôles des pull requests, audit des dépendances et build Windows en place. La signature arrive avec WCL-039, les sommes avec WCL-041 et la publication avec WCL-040.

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

Le dépôt étant privé, les minutes GitHub Actions sont décomptées du quota du compte, et une minute Windows compte double. Les jobs Linux portent tout ce qui ne dépend pas de Windows. Le job `rust-windows` compile Tauri : 10 min au premier passage sans cache (mesuré le 12 décembre 2026), d'où le cache Cargo sur les deux jobs Rust et le cache npm sur les jobs qui installent l'interface.

### Build Windows

Le workflow `build` construit le build release (`npx tauri build -- --locked`), puis [`scripts/windows-artifacts.ps1`](../../scripts/windows-artifacts.ps1) rassemble les fichiers publiés sous leurs noms de release. Ensuite, [`scripts/installer-smoke.ps1`](../../scripts/installer-smoke.ps1) installe l'installeur en silence sur le runner, vérifie l'installation, puis désinstalle deux fois : une fois simplement, une fois avec la suppression des données. Les fichiers restent 30 jours dans les artefacts du run.

- **Installeur NSIS par utilisateur**, en français : installé dans `%LOCALAPPDATA%\Wildya CPS Limiter`, inscrit sous `HKCU`, sans droits administrateur. WebView2 est téléchargé au besoin.
- **Désinstallation** : retire aussi le démarrage avec Windows, que l'application écrit elle-même dans la clé Run. Avec « Supprimer les données de l'application », elle retire aussi `%APPDATA%\Wildya\CPS Limiter`. Une mise à jour ne touche à rien de cela. Crochets dans [`windows/hooks.nsh`](../../apps/desktop/src-tauri/windows/hooks.nsh).
- **Archive portable** : l'exécutable seul, renommé `Wildya CPS Limiter.exe`. Mêmes réglages que l'installeur, dans `%APPDATA%`. WebView2 doit être présent : Windows 11 l'inclut.
- **Sommes** : [`scripts/checksums.mjs`](../../scripts/checksums.mjs) écrit `SHA256SUMS.txt` au format de `sha256sum` (`write`) et le revérifie (`verify`). La vérification échoue sur une somme différente, un fichier absent ou un fichier non listé. Le build écrit les sommes ; la release les revérifie après le téléchargement des artefacts, puis sur les fichiers de la release publiée. Procédure des joueurs : [INSTALLATION.md](../user/INSTALLATION.md#vérifier-le-téléchargement).
- **Versions** : [`scripts/check-versions.mjs`](../../scripts/check-versions.mjs) compare `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, `package.json` et `package-lock.json`. Avec un tag en argument, il compare aussi le tag. Le job `versions` le lance sur chaque pull request.

En local, mêmes commandes : `npx tauri build -- --locked` dans `apps/desktop`, puis `./scripts/windows-artifacts.ps1`. Le test d'installation refuse de tourner hors de la CI : il écrit la valeur de démarrage et des réglages de test, qui écraseraient ceux du poste.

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
  participant S as Service de signature
  participant GH as GitHub Releases

  M->>D: Toutes les PR du jalon fusionnées
  M->>R: Crée la branche, version et CHANGELOG
  M->>R: Banc physique (T1, T3, T6, T7)
  R->>Main: PR, revue, CI verte, merge commit
  M->>Main: Tag signé vX.Y.Z
  Main->>CI: Déclenche le workflow (environnement release protégé)
  CI->>CI: Build Windows x64 (installeur NSIS + archive portable)
  CI->>S: Signature Authenticode (signCommand)
  S-->>CI: Binaires signés et horodatés
  CI->>CI: Vérifie les signatures, calcule SHA256SUMS.txt
  CI->>CI: Signe la mise à jour (minisign), écrit latest.json
  CI->>GH: Brouillon de release avec fichiers et notes
  M->>GH: Relit, publie (prerelease si -beta ou -rc)
  M->>D: Fusionne main dans develop
```

### Fichiers publiés

| Fichier | Contenu |
| --- | --- |
| `Wildya.CPS.Limiter_x.y.z_x64-setup.exe` | Installeur par utilisateur |
| `Wildya.CPS.Limiter_x.y.z_x64-portable.zip` | Exécutable seul, sans installation |
| `SHA256SUMS.txt` | Sommes SHA-256 de tous les fichiers ci-dessus |
| `latest.json` et `.sig` | Manifeste de mise à jour signé (minisign) |

### Secrets

Rangés dans les secrets du dépôt tant qu'il est privé (GitHub Free n'offre pas d'environnement protégé sur un dépôt privé), puis dans l'environnement GitHub `release`, qui exige une validation manuelle, quand il devient public :

| Secret ou variable | Usage |
| --- | --- |
| Variable `WCL_SIGN_COMMAND` | Commande du service de signature, avec `{file}` |
| Secret `WCL_SIGN_ENV` | Identifiants du service de signature, une ligne `NOM=valeur` par variable |
| `TAURI_SIGNING_PRIVATE_KEY` et son mot de passe | Signature du manifeste de mise à jour |

Aucun de ces secrets n'apparaît dans le dépôt, dans un journal ou dans un artefact.

## Correctif urgent

1. Branche `hotfix/x.y.z` depuis `main`.
2. Correctif et test, PR vers `main`, revue, CI verte.
3. Tag, release comme ci-dessus.
4. Fusion de `main` dans `develop`.

## Distribution aux joueurs

Décision du 13 décembre 2026 (Q8) : **ce dépôt devient public à la v1.0.0**. Les joueurs téléchargent depuis ses GitHub Releases, et la mise à jour automatique lit `latest.json` sur la dernière release stable. D'ici là, les releases sont privées : une préversion ne sert qu'aux tests.

## Signature

Décision du 13 décembre 2026 (Q7) : la signature Authenticode est câblée dès maintenant (WCL-039), mais elle reste inactive tant que les secrets du service de signature n'existent pas. Une préversion (`-beta`, `-rc`) peut sortir sans signature ; Windows SmartScreen avertira alors les joueurs. Une version stable refuse de sortir sans signature. Signataire et service restent à choisir avant la v1.0.0.

Fonctionnement :

- **Signature.** La release appelle le build avec `sign: true` quand la variable de dépôt `WCL_SIGN_COMMAND` existe. Tauri passe alors chaque binaire à [`scripts/sign.ps1`](../../scripts/sign.ps1) : l'exécutable, les modules NSIS, le désinstalleur et l'installeur. Le script lance `WCL_SIGN_COMMAND`, avec `{file}` remplacé par le fichier. Les identifiants du service arrivent par le secret `WCL_SIGN_ENV`, une ligne `NOM=valeur` par variable d'environnement, masquées dans les journaux.
- **Vérification.** [`scripts/verify-signature.ps1`](../../scripts/verify-signature.ps1) contrôle l'installeur et l'exécutable de l'archive portable après chaque build. Une signature n'est acceptée que si Windows la dit valide, qu'elle est intégrée au fichier, horodatée et au nom de l'éditeur attendu. Un fichier signé mais refusé fait toujours échouer le build. Un fichier non signé ne fait échouer que les versions stables (`require-signature`).

Pour activer la signature, une fois le service choisi :

1. Créer la variable de dépôt `WCL_SIGN_COMMAND`, par exemple `signtool sign /fd sha256 /tr <horodateur RFC 3161> /td sha256 <options du service> {file}`.
2. Créer le secret `WCL_SIGN_ENV` avec les identifiants du service.
3. Si l'outil du service n'est pas sur le runner Windows, ajouter son installation au workflow `build`, avant l'étape « Signature ».
4. Pousser un tag de préversion, puis vérifier que l'étape « Signatures » affiche chaque fichier « signé ».

# Intégration continue et releases

> **Cible.** Aujourd'hui, seule la CI de documentation et la recherche de secrets tournent. Les étapes de code arrivent avec WCL-037, le build Windows avec WCL-038, la signature avec WCL-039 et la publication avec WCL-040 et WCL-041.

## Pipeline CI/CD

```mermaid
flowchart TB
  Dev["Branche feature/* ou fix/*"] -->|pull request| PR

  subgraph PR["Contrôles de chaque pull request"]
    direction LR
    subgraph Now["Actifs"]
      direction TB
      Docs["docs<br/>markdownlint · liens"]
      Sec["secrets<br/>Gitleaks"]
      Front["frontend<br/>npm ci · typecheck · lint · Vitest · build"]
      RustL["rust-linux<br/>fmt · clippy · tests cps-engine"]
      RustW["rust-windows<br/>clippy · tests workspace · types du contrat"]
    end
    subgraph Next["À venir"]
      direction TB
      Build["build-check<br/>tauri build sans signature"]
      Audit["audit<br/>cargo deny · npm audit"]
    end
  end

  PR -->|tous verts + revue| Merge["Squash and merge<br/>dans develop"]
  Merge --> Rel["Branche release/x.y.z"]
  Rel -->|PR vers main| Main["main"]
  Main -->|tag vX.Y.Z| Release["Workflow release<br/>voir ci-dessous"]
```

La recherche de secrets et l'audit des dépendances tournent aussi chaque semaine, même sans pull request.

| Job | Système | Aujourd'hui |
| --- | --- | --- |
| `docs` | Ubuntu | Actif |
| `secrets` (workflow `security`) | Ubuntu | Actif |
| `frontend` | Ubuntu | Actif (WCL-010) |
| `rust-linux` | Ubuntu | Actif (WCL-011) |
| `rust-windows` | Windows | Actif (WCL-011, WCL-009, WCL-012) |
| `build-check` | Windows | À venir (WCL-038) |
| `audit` | Ubuntu | À venir (WCL-036, WCL-037) |

Le dépôt étant privé, les minutes GitHub Actions sont décomptées du quota du compte, et une minute Windows compte double. Les jobs Linux portent tout ce qui ne dépend pas de Windows. Le job `rust-windows` compile Tauri : 10 min au premier passage sans cache (mesuré le 12 décembre 2026), d'où le cache Cargo sur les deux jobs Rust et le cache npm sur les jobs qui installent l'interface.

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
| `Wildya.CPS.Limiter_x.y.z_x64-setup.exe` | Installeur par utilisateur, signé |
| `Wildya.CPS.Limiter_x.y.z_x64-portable.zip` | Exécutable signé, sans installation |
| `SHA256SUMS.txt` | Sommes SHA-256 de tous les fichiers ci-dessus |
| `latest.json` et `.sig` | Manifeste de mise à jour signé (minisign) |

### Secrets

Rangés dans l'environnement GitHub `release`, qui exige une validation manuelle :

| Secret | Usage |
| --- | --- |
| Identifiants du service de signature | Signature Authenticode, sans jamais exposer la clé privée |
| `TAURI_SIGNING_PRIVATE_KEY` et son mot de passe | Signature du manifeste de mise à jour |

Aucun de ces secrets n'apparaît dans le dépôt, dans un journal ou dans un artefact.

## Correctif urgent

1. Branche `hotfix/x.y.z` depuis `main`.
2. Correctif et test, PR vers `main`, revue, CI verte.
3. Tag, release comme ci-dessus.
4. Fusion de `main` dans `develop`.

## Distribution aux joueurs

Les releases d'un dépôt privé ne sont visibles que de ses membres, et la mise à jour automatique ne peut pas lire `latest.json` sans authentification. Avant la phase 5, il faut choisir le canal public (question Q8 de l'ADR) :

- rendre le dépôt public à la v1.0.0 ;
- publier les releases dans un dépôt public séparé, sans le code ;
- héberger les binaires et `latest.json` sur wildya.fr.

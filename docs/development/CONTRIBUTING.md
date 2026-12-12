# Guide de développement

Installation, environnement, commandes, tests et conventions. Les règles Git, de tickets et de revue sont dans le [CONTRIBUTING.md](../../CONTRIBUTING.md) à la racine.

> **État actuel : squelette complet (WCL-009 à WCL-011).** L'application se lance et se construit ; le moteur et les écrans arrivent avec les phases 2 et 3.

## Environnement

| Outil | Version | Rôle |
| --- | --- | --- |
| Windows 10 22H2 ou Windows 11, x64 | — | Le hook et l'application ne tournent que sous Windows. |
| Rust, chaîne MSVC (`x86_64-pc-windows-msvc`) | 1.100.1, fixée par `rust-toolchain.toml` | Moteur et hôte Tauri |
| Visual Studio Build Tools, charge « Développement Desktop en C++ » | 2022 ou plus récent | Éditeur de liens MSVC et SDK Windows |
| WebView2 Runtime | Préinstallé sous Windows 11 | Rendu de l'interface |
| Node.js | 24 (LTS), fixée par `.nvmrc` | Interface, Vite, outils |
| Git | Récent | — |

`crates/cps-engine` n'a aucune dépendance Windows : il se compile et se teste aussi sous Linux et macOS.

## Installation

```powershell
git clone https://github.com/Hitow0/wildya-cps-limiter.git
```

```powershell
cd wildya-cps-limiter
```

```powershell
npm ci
```

```powershell
npm run tauri dev
```

`cargo` doit être dans le `PATH` (`%USERPROFILE%\.cargo\bin`) : la CLI Tauri l'appelle.

## Commandes

| Commande | Effet | Disponible |
| --- | --- | --- |
| `npx markdownlint-cli2 "**/*.md"` | Vérifie la documentation | Oui |
| `npm run tauri dev` | Lance l'application en développement, rechargement à chaud de l'interface | Oui |
| `npm run tauri build` | Construit l'application et l'installeur NSIS, non signés (`target/release/bundle/nsis`) | Oui |
| `npm run dev` | Interface seule dans le navigateur, sur `http://127.0.0.1:1420` | Oui |
| `npm run typecheck` | Vérifie les types TypeScript | Oui |
| `npm run lint` | ESLint et Prettier | Oui |
| `npm test` | Tests de l'interface (Vitest) | Oui |
| `cargo test --workspace` | Tests Rust | Oui |
| `cargo fmt --all --check` | Format Rust | Oui |
| `cargo clippy --workspace --all-targets -- -D warnings` | Analyse Rust | Oui |
| `cargo deny check` | Licences, sources et vulnérabilités des dépendances (`cargo install cargo-deny`) | Oui |

## Tests

La stratégie complète, le banc de test et les tests du prototype sont dans [TESTING.md](TESTING.md). En résumé :

- toute règle de `cps-engine` a un test unitaire et une propriété vérifiée sur des flux aléatoires ;
- un bug corrigé arrive avec le test qui l'aurait détecté ;
- un résultat de mesure n'est écrit dans la documentation qu'après avoir été mesuré, avec le protocole et la machine.

## Conventions

### Rust

- `rustfmt` par défaut, `clippy` sans avertissement.
- `cps-engine` : `#![forbid(unsafe_code)]`, aucune dépendance hors bibliothèque standard sans justification, aucune lecture d'horloge (l'instant est un paramètre).
- `win-input` : chaque bloc `unsafe` porte un commentaire `// SAFETY:` qui dit pourquoi il est sûr.
- Dans le callback du hook : aucune allocation, aucun verrou, aucune E/S, aucun `panic` possible (pas d'`unwrap`, pas d'indexation non vérifiée). Un `panic` qui traverse la frontière FFI arrête le processus.
- Erreurs typées (`thiserror`) dans les bibliothèques, `anyhow` réservé à l'hôte.

### TypeScript et React

- `strict` activé, aucun `any` non justifié.
- Composants fonctionnels, un dossier par fonctionnalité (`features/dashboard`, `features/clicks`…).
- Couleurs, rayons et espacements uniquement via les jetons du [design system](../design/DESIGN_SYSTEM.md) ; aucune valeur en dur.
- Les types du contrat avec Rust sont générés, jamais écrits à la main : après un changement dans `contract.rs`, lancer `cargo test -p wcl-desktop` et versionner `apps/desktop/src/types/generated/`. La CI échoue s'ils sont en retard.
- L'interface ne parle à l'hôte que par `src/services/host.ts`.
- La timeline temps réel dessine en Canvas 2D, hors du rendu React.

### Textes de l'interface

Français, tutoiement, phrases courtes (voir la section « Ton » du design system). Les chaînes passent par un fichier de traduction dès WCL-022, pour préparer Q6.

### Documentation

- Un changement de comportement met à jour le document concerné dans la même pull request.
- Les diagrammes sont en Mermaid, dans le Markdown, pour être relus en diff.
- Une décision d'architecture nouvelle ou modifiée passe par l'ADR.

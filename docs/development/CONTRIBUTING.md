# Guide de développement

Installation, environnement, commandes, tests et conventions. Les règles Git, de tickets et de revue sont dans le [CONTRIBUTING.md](../../CONTRIBUTING.md) à la racine.

## Environnement

| Outil | Version | Rôle |
| --- | --- | --- |
| Windows 10 22H2 ou 11, Linux ou macOS 11 et plus | — | Chaque système compile et teste sa propre couche souris. |
| Rust | 1.100.1, fixée par `rust-toolchain.toml` | Moteur et hôte Tauri |
| Windows : Visual Studio Build Tools, charge « Développement Desktop en C++ », et WebView2 | 2022 ou plus récent ; WebView2 est inclus dans Windows 11 | Éditeur de liens, SDK, rendu de l'interface |
| Linux : WebKitGTK 4.1 et AppIndicator | Paquets ci-dessous | Rendu de l'interface, icône |
| macOS : outils en ligne de commande Xcode | Récents | Éditeur de liens, SDK |
| Node.js | 24 (LTS), fixée par `.nvmrc` | Interface, Vite, outils |
| Git | Récent | — |

Paquets Debian et Ubuntu, comme dans la CI :

```bash
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev xvfb
```

## Installation

```bash
git clone https://github.com/Hitow0/wildya-cps-limiter.git
```

```bash
cd wildya-cps-limiter
```

```bash
npm ci
```

```bash
npm run tauri dev
```

`cargo` doit être dans le `PATH` (`%USERPROFILE%\.cargo\bin` ou `~/.cargo/bin`) : la CLI Tauri l'appelle.

## Commandes

| Commande | Effet | Disponible |
| --- | --- | --- |
| `npx markdownlint-cli2 "**/*.md"` | Vérifie la documentation | Oui |
| `npm run tauri dev` | Lance l'application en développement, rechargement à chaud de l'interface | Oui |
| `npm run tauri build` | Construit l'application et les paquets du système courant, non signés (`target/release/bundle`) | Oui |
| `npm run dev` | Interface seule dans le navigateur, sur `http://127.0.0.1:1420` | Oui |
| `npm run typecheck` | Vérifie les types TypeScript | Oui |
| `npm run lint` | ESLint et Prettier | Oui |
| `npm test` | Tests de l'interface (Vitest) | Oui |
| `cargo test --workspace` | Tests Rust ; sous Linux, avec `xvfb-run -a` devant | Oui |
| `cargo test -p mouse-input` | Couche souris du système courant | Oui |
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
- `mouse-input` : un dossier par système, le code commun à la racine. Chaque bloc `unsafe` porte un commentaire `// SAFETY:` qui dit pourquoi il est sûr.
- Pendant une décision : aucune allocation, aucun verrou, aucune E/S, aucun `panic` possible (pas d'`unwrap`, pas d'indexation non vérifiée). Un `panic` qui traverse la frontière FFI arrête le processus.
- Erreurs typées (`thiserror`) dans les bibliothèques, `anyhow` réservé à l'hôte.

### TypeScript et React

- `strict` activé, aucun `any` non justifié.
- Composants fonctionnels, dans `src/components` ; composants du design system dans `src/components/ui`.
- Couleurs, rayons et espacements uniquement via les jetons du [design system](../design/DESIGN_SYSTEM.md) ; aucune valeur en dur.
- Les types du contrat avec Rust sont générés, jamais écrits à la main : après un changement dans `contract.rs`, lancer `cargo test -p wcl-desktop` et versionner `apps/desktop/src/types/generated/`. La CI échoue s'ils sont en retard.
- L'interface ne parle à l'hôte que par `src/services/host.ts`.
- Le graphe place chaque barre une fois et ne déplace que le ruban qui les porte.

### Textes de l'interface

Français, tutoiement, phrases courtes (voir la section « Ton » du design system). Tous les textes sont dans `src/text.ts`.

### Documentation

- Un changement de comportement met à jour le document concerné dans la même pull request.
- Les diagrammes sont en Mermaid, dans le Markdown, pour être relus en diff.
- Une décision d'architecture nouvelle ou modifiée passe par l'ADR.

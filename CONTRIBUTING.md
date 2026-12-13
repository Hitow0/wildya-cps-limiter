# Contribuer

Ce document fixe les règles Git, de tickets et de revue. L'installation de l'environnement, les commandes et les conventions de code sont dans [docs/development/CONTRIBUTING.md](docs/development/CONTRIBUTING.md).

## Avant de coder

1. Chaque changement part d'un ticket (issue `WCL-xxx`). Pas de ticket, pas de branche.
2. Les tickets se traitent dans l'ordre de la [feuille de route](ROADMAP.md) et de leurs dépendances.
3. Une décision d'architecture qui change passe d'abord par une révision de l'[ADR](docs/adr/ADR-001.md).
4. Le moteur n'est développé qu'après le verdict du prototype technique (WCL-021).

## Branches

| Branche | Rôle | Part de | Fusionne dans |
| --- | --- | --- | --- |
| `main` | Version stable, toujours publiable | — | — |
| `develop` | Intégration | `main` | `main` via `release/*` |
| `feature/WCL-xxx-sujet` | Nouvelle fonctionnalité | `develop` | `develop` |
| `fix/WCL-xxx-sujet` | Correction | `develop` | `develop` |
| `release/x.y.z` | Préparation d'une version | `develop` | `main` et `develop` |
| `hotfix/x.y.z` | Correction urgente en production | `main` | `main` et `develop` |

Exemple : `feature/WCL-016-sliding-window`.

`main` et `develop` ne reçoivent que des pull requests : pas de push direct, pas de force push.

> **Protection de branche.** Tant que le dépôt était privé, GitHub Free n'autorisait ni la protection de branche ni les rulesets (essai du 12 décembre 2026, réponse HTTP 403) : ces règles tenaient par discipline. Le dépôt est public depuis le 13 décembre 2026, et la protection est active ce jour-là sur `main` et `develop`, administrateurs compris : pull request obligatoire, contrôles `docs`, `secrets`, `frontend`, `rust-linux` et `rust-windows` requis, conversations résolues, ni force push ni suppression.

## Licence des contributions

Le dépôt est sous [GPL-3.0-only](LICENSE). Proposer une pull request, c'est accepter qu'elle soit publiée sous cette licence.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/fr/v1.0.0/), en anglais, au présent :

```text
<type>(<portée>): <résumé>

<corps facultatif : le pourquoi, pas le comment>

Refs: WCL-xxx
```

| Type | Usage |
| --- | --- |
| `feat` | Nouvelle fonctionnalité |
| `fix` | Correction de bug |
| `docs` | Documentation seule |
| `refactor` | Restructuration sans changement de comportement |
| `test` | Ajout ou correction de tests |
| `perf` | Amélioration mesurée des performances |
| `chore` | Maintenance, outillage |
| `ci` | Intégration et livraison continues |

Portées usuelles : `engine`, `input`, `limiter`, `ui`, `tray`, `config`, `stats`, `docs`, `ci`, `release`.

Exemples :

```text
feat(limiter): implement sliding window CPS limiter
fix(input): prevent stuck mouse button state
docs(architecture): document input processing
ci(release): publish signed Windows installer
```

## Pull requests

Chaque pull request :

- a un objectif précis et une seule raison d'exister ;
- référence son ticket (`Closes #16` pour WCL-016) ;
- inclut les tests nécessaires et passe la CI ;
- met à jour la documentation touchée (et les diagrammes s'ils ne correspondent plus) ;
- est relue avant fusion ;
- est fusionnée par « squash and merge » dans `develop`, par « merge commit » de `release/*` vers `main`.

Le modèle de description est proposé automatiquement ([PULL_REQUEST_TEMPLATE.md](.github/PULL_REQUEST_TEMPLATE.md)).

## Tickets

Un ticket contient : identifiant, titre, description, objectif, critères d'acceptation, dépendances, priorité, estimation et labels. Le modèle « Ticket » des issues impose ces champs.

| Label | Sens |
| --- | --- |
| `epic:*` | Epic du PRD (design, architecture, moteur, interface, qualité, devops) |
| `type:*` | Nature du travail (feature, docs, test, ci, design, research, deps) |
| `P0`, `P1`, `P2` | Priorité : bloquant, important, souhaitable |

Les jalons GitHub correspondent aux phases de la [feuille de route](ROADMAP.md).

## Ce qui n'entre jamais dans le dépôt

- Une clé privée, un certificat de signature, un mot de passe ou un jeton : ils vivent dans les secrets GitHub ou le service de signature.
- Des journaux de mesure bruts du banc de test (seuls les résultats agrégés vont dans la documentation).
- Du code qui injecte, retarde ou fabrique des clics, ou qui touche au clavier.

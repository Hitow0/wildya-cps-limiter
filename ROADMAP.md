# Feuille de route

Chaque phase se termine par une vérification, pas par une date. Rien n'est considéré comme fait sans test ou mesure. Les tickets sont des issues GitHub : `WCL-001` est l'issue n°1, et ainsi de suite.

```mermaid
flowchart LR
  P0["Phase 0<br/>Discovery et design"] --> P1["Phase 1<br/>Dépôt et architecture"]
  P1 --> PT["Prototype technique<br/>T1 à T10, go ou no-go"]
  PT --> P2["Phase 2<br/>Moteur"]
  P2 --> P3["Phase 3<br/>Interface"]
  P3 --> P4["Phase 4<br/>Stabilisation"]
  P4 --> P5["Phase 5<br/>Release v1.0.0"]
```

## Phase 0 · Discovery et design

**Statut : terminée le 12 décembre 2026.**

- Charte du site Wildya analysée, design system, maquette navigable de tous les écrans et états.
- ADR-001 acceptée : hook `WH_MOUSE_LL`, fenêtre glissante, lissage pensé en ticks, debounce, Rust et Tauri 2.
- Tickets : WCL-001 à WCL-007.

## Phase 1 · Dépôt et architecture

**Statut : terminée le 12 décembre 2026.**

- Dépôt, documentation, diagrammes, règles Git, modèles GitHub, CI de documentation, tickets (WCL-008, WCL-013).
- Squelette Tauri 2 (#49), React et TypeScript (#48), espace de travail Rust (#47), contrat frontend/backend typé (#50), CI complète du code (#51).

## Prototype technique (étape 4 du PRD)

**Statut : terminé le 12 décembre 2026.** Banc automatique passé (blocage, T3, chien de garde). En jeu, blocage et limite validés sur Lunar 1.8.9 ; lissage révisé pour ne plus retirer de clics sous la limite. **R2 confirmé sur Minecraft 26.2** : le hook n'y bloque pas les clics en jeu. Décision : la V1 vise la 1.8.9 et la 1.7.10, présumées compatibles comme Lunar 1.8.9. T5 à T10 sont reportés sur le build final (WCL-035). Résultats : [PROTOTYPE.md](docs/development/PROTOTYPE.md).

Binaire Rust sans interface qui répond à une question : bloquer un appui dans le hook l'empêche-t-il d'atteindre Minecraft, sur 1.8.9 comme sur une version récente ? Tests T1 à T10 de l'ADR, banc décrit dans [TESTING.md](docs/development/TESTING.md). Ticket : WCL-021.

Si R2 (blocage invisible pour le jeu) ou R4 (avis défavorable de l'équipe anticheat) se confirme, la suite est rediscutée avant toute ligne de moteur.

## Phase 2 · Moteur

**Statut : en cours depuis le 12 décembre 2026.** Fait : fenêtre glissante (#52).

Détection des appuis, fenêtre glissante, lissage, debounce, No Debounce, sécurité appui et relâchement, tests unitaires. Tickets WCL-014 à WCL-020 et WCL-044.

## Phase 3 · Interface

Layout, tableau de bord, CPS en direct, timeline, histogramme, limiteur, paramètres, zone de notification, notifications. Tickets WCL-022 à WCL-030.

## Phase 4 · Stabilisation

Connexion moteur et interface, cycle de vie, tests d'intégration, performance, compatibilité, audit de sécurité. Tickets WCL-031 à WCL-036.

## Phase 5 · Release

CI de build Windows, signature Authenticode, publication des releases, sommes SHA-256, documentation de déploiement, release candidate. Tickets WCL-037 à WCL-043.

Avant cette phase, trancher Q7 (qui signe) et Q8 (où les joueurs téléchargent l'app).

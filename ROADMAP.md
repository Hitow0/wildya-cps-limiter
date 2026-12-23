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

**Statut : terminée le 12 décembre 2026.** Fenêtre glissante (#52), décision Smart (#53), debounce (#54), No Debounce (#55), métriques (#56), propriétés du moteur vérifiées par proptest (#57). Points ouverts : Q1 et le tableau de simulation de référence (#17), sortie de veille et désactivation pendant un appui maintenu à vérifier sur l'app (#19), debounce sur d'autres souris (#44).

Détection des appuis, fenêtre glissante, lissage, debounce, No Debounce, sécurité appui et relâchement, tests unitaires. Tickets WCL-014 à WCL-020 et WCL-044.

## Phase 3 · Interface

**Statut : terminée le 12 décembre 2026.** Hook souris et périmètre (#58, #59), interface (#60 à #63), paramètres (#64), zone de notification (#65), bandeaux et notifications (#66).

Layout, tableau de bord, CPS en direct, timeline, histogramme, limiteur, paramètres, zone de notification, notifications. Tickets WCL-022 à WCL-030.

## Phase 4 · Stabilisation

**Statut : terminée le 13 décembre 2026.** Tests d'intégration (#67 à #69), mesures de performance (#70), audit de sécurité (#71), tests en jeu du build final et leurs corrections (#72 à #74). Reste pour la compatibilité (#35) : Windows 10 22H2, d'autres clients 1.8.9, la 1.7.10 et T10.

Connexion moteur et interface, cycle de vie, tests d'intégration, performance, compatibilité, audit de sécurité. Tickets WCL-031 à WCL-036.

## Phase 5 · Release

**Statut : en cours depuis le 13 décembre 2026.** Fait : build Windows et installeur (#75), sommes SHA-256 et guide du joueur (#76), signature Authenticode câblée (#77), mises à jour automatiques signées et workflow de release (#78), documentation de déploiement (WCL-042), clé de mise à jour créée et vérifiée. v1.0.0-rc.1 publiée le 13 décembre 2026 (#80 à #82). Le même jour : code sous GPL-3.0 et dépôt public (Q5, Q8 avancée), candidature à SignPath Foundation refusée (projet trop récent), d'où des versions sans signature Authenticode, v1.0.0 comprise (Q7). Reste : les tests en jeu de la rc (WCL-043), puis la v1.0.0.

CI de build Windows, signature des mises à jour, publication des releases, sommes SHA-256, documentation de déploiement, release candidate. Tickets WCL-037 à WCL-043.

Q8 tranchée le 13 décembre 2026, puis avancée : le dépôt est public depuis la v1.0.0-rc.1, et ses releases sont le canal de téléchargement. Q7 : pas de signature Authenticode, v1.0.0 comprise, après le refus de SignPath Foundation le 13 décembre 2026 ; pas de nouvelle candidature. macOS et Linux : abandonnés le 13 décembre 2026, repris le 22 décembre 2026.

## Refonte du 22 décembre 2026

**Statut : code terminé, tests en jeu à faire.** Avant la v1.0.0 :

- interface ramenée à une page ;
- Smart CPS (10 à 20 CPS) et Debounce (0 à 20 ms) séparés, rien de retiré sous la limite, l'épée ne s'arrête pas ;
- versions Linux et macOS, mises à jour comprises.

Reste : essayer Smart CPS en jeu, Linux et macOS sur de vraies machines ([liste](docs/development/TESTING.md#linux-et-macos--à-vérifier-à-la-main)), puis une nouvelle préversion.

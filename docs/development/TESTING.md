# Stratégie de test

> Ce document dit ce qui est testé et comment. Les résultats ne sont jamais écrits avant d'avoir été mesurés.

## Niveaux

| Niveau | Cible | Outil | Où |
| --- | --- | --- | --- |
| Unitaire | Règles de `cps-engine` | `cargo test` | CI, Linux et Windows |
| Propriétés | Garanties de `cps-engine` sur des flux aléatoires | `proptest` | CI |
| Simulation | Flux enregistrés ou synthétiques rejoués dans le moteur | Tests Rust, fichiers CSV de référence | CI |
| Intégration Windows | Installation et retrait du hook, chien de garde, cycle de vie | Tests Rust sur runner Windows | CI |
| Interface | Composants et états | Vitest, Testing Library | CI |
| Banc physique | Blocage effectif en jeu, latence, compatibilité | Banc décrit ci-dessous | Manuel, avant chaque release |

## Propriétés de `cps-engine`

Vérifiées par proptest (`crates/cps-engine/tests/properties.rs`), 2000 flux aléatoires par propriété : rebonds, butterfly, rafales, pauses, deux boutons, changements de mode, de limite, de lissage et de debounce en cours de flux.

1. Sur toute fenêtre ]t − 1000, t], le nombre d'appuis transmis ne dépasse pas la limite en vigueur.
2. Chaque relâchement est transmis.
3. Chaque événement reçu obtient exactement une décision, et seuls des événements reçus sont transmis (rien n'est ajouté).
4. Une décision ne dépend que des événements passés (rien n'est retardé ni révisé).
5. En No Debounce, tout est transmis.
6. Avec lissage actif et au moins N − 3 appuis transmis dans la seconde, un appui transmis est à au moins 25 ms du précédent transmis.
7. Avec debounce d, un appui transmis est à au moins d du front précédent.

Contrôle des propriétés elles-mêmes, le 12 décembre 2026 : deux erreurs volontaires injectées dans le moteur (demi-tick ramené à 20 ms, relâchement qui ne déplace plus le front) font chacune échouer une propriété, puis le moteur est restauré.

## Tests unitaires de référence

Les exemples de [CPS_ALGORITHM.md](../architecture/CPS_ALGORITHM.md#exemples) sont des tests : fenêtre seule à la limite 5, seau de jetons à la limite 18, demi-tick, debounce sur appui et sur relâchement. Les cas limites de ce document ont chacun un test.

## Intégration Windows

Tests automatiques de `crates/win-input`. Sauf les deux derniers, aucun ne touche à la souris :

- **Chemin du callback** : la fonction appelée par le callback reçoit des messages fabriqués (appuis, relâchements, mouvements, molette, drapeau `LLMHF_INJECTED`). Vérifié : mouvements, molette et boutons latéraux non examinés ; bouton non limité ou hors périmètre transmis sans être compté ; injecté transmis, non compté, signalé ; relâchement jamais supprimé ; réglages publiés lus à l'événement suivant.
- **Aucune allocation** : un allocateur de test compte les allocations du thread pendant 6000 événements (rebonds, limite, lissage, injectés). Le test échoue bien si une allocation est ajoutée au callback.
- **Cycle de vie** : vrai hook installé, deuxième démarrage refusé, remise à zéro traitée par le thread du hook, arrêt, redémarrage. Chaque transition du diagramme d'[OVERVIEW.md](../architecture/OVERVIEW.md#cycle-de-vie-du-moteur) est testée dans l'hôte (`lifecycle_follows_the_diagram`).
- **Sortie de veille** : une notification de reprise remet le moteur à zéro sur le thread du hook ; une mise en veille ne touche à rien.
- **Chien de garde** : règle des 500 ms, délai de 2 s entre réinstallations, inaction quand la fenêtre est hors d'atteinte.
- **Plantage simulé** (`tests/crash.rs`) : un processus enfant installe le vrai hook puis meurt d'un `abort`, comme un `panic` en release. Un hook témoin, installé avant celui de l'enfant, chronomètre un déplacement injecté sur place. Enfant vivant : le déplacement arrive aussitôt. Enfant suspendu : il n'arrive plus, preuve que le hook de l'enfant est sur le chemin de la souris. Après le plantage : il arrive aussitôt, le hook a été retiré par Windows. Un objet de travail tue l'enfant si le test s'interrompt.
- **Clics injectés de bout en bout** (`tests/injected.rs`) : le test crée sa propre fenêtre, toujours au-dessus et sans activation, y place le curseur et envoie trois clics par `SendInput`, en périmètre global avec une limite de 1. Vérifié : les trois appuis arrivent à la fenêtre (transmis), aucun n'est décidé par le moteur (non comptés, sinon le deuxième serait supprimé), les appuis et relâchements sont signalés injectés, et le périmètre ne prend pas la fenêtre du test pour le premier plan. Aucun clic n'est envoyé si la fenêtre n'est pas sous le curseur ; le curseur est remis à sa place. Contrôle : le test échoue si le moteur compte les clics injectés (1 appui reçu sur 3) ou si le périmètre croit l'événement de premier plan.

Les deux derniers tests déplacent ou gèlent la souris un instant : ignorés par défaut, ils tournent dans une étape à part de la CI Windows (`cargo test -p win-input -- --ignored`), où `WCL_REQUIRE_INPUT=1` change l'absence d'entrée souris en échec plutôt qu'en faux succès.

Le blocage de vrais appuis, qu'aucun logiciel ne peut produire, se vérifie sur le banc physique et en jeu (T1, T2).

L'interface est testée par Vitest sur un hôte simulé (`FakeHost`) : instantanés, états du moteur, bandeaux système, modale des paramètres, pages Clics et Limiteur.

## Banc physique

- Clics physiques reproductibles : une carte Arduino Leonardo vue comme souris USB, donc non marquée « injectée ».
- Serveur Paper local avec un plugin qui journalise les coups reçus par seconde, par tick et par joueur.
- Windows 10 22H2 et Windows 11 à jour, en machine réelle (pas de machine virtuelle pour les mesures de latence).
- Journal CSV horodaté QPC côté application, comparé ligne à ligne au journal du serveur.

Les journaux bruts restent hors du dépôt ; seuls les résultats agrégés et le protocole vont dans la documentation.

## Prototype technique (WCL-021)

Les tests T1 à T10 de l'[ADR-001](../adr/ADR-001.md#prototype-technique-étape-4) sont passés par un binaire Rust sans interface, avant tout développement du moteur. Chaque test donne un verdict écrit : réussi, échoué ou non concluant, avec les mesures. Code dans [prototype/input-probe](../../prototype/input-probe/README.md), résultats et protocole des tests en jeu dans [PROTOTYPE.md](PROTOTYPE.md). Étape close le 12 décembre 2026 : T5 à T10 sont passés sur le build final (WCL-035).

| Id | Sujet |
| --- | --- |
| T1, T2 | Blocage effectif sur 1.8.9 et sur une version récente |
| T3 | Latence du hook (p99 sous 1 ms) |
| T4 | Retrait du hook par Windows et réinstallation |
| T5 | Minecraft lancé en administrateur |
| T6 | Relâchement d'un appui bloqué |
| T7 | Endurance, processeur et mémoire |
| T8 | Cohabitation avec logiciels de souris, overlays, antivirus |
| T9 | Debounce sur de vraies souris |
| T10 | Clics par tick, lissage désactivé puis Standard |

## Performance

| Mesure | Cible | Méthode |
| --- | --- | --- |
| Temps dans le hook, p99 | < 1 ms | QPC à l'entrée et à la sortie, 100 000 appuis, build release |
| Processeur, fenêtre fermée | < 1 % | 10 min de butterfly à 25 CPS, compteurs de performance Windows |
| Mémoire, fenêtre fermée | < 40 Mo | Idem, jeu de travail privé |
| Rafraîchissement de l'interface | 30 images/s stables | Outils de performance de WebView2 |

## Compatibilité

Matrice complète dans l'ADR : 1.8.9 vanilla et clients tiers, 1.7.10, Minecraft en administrateur, sur Windows 10 22H2 et Windows 11. Les versions 1.13 et plus sont hors V1. Une case ne passe à « compatible » qu'après T1 ou T2 sur cette combinaison.

## Avant chaque release

- CI verte sur la branche `release/*`.
- T1, T3, T6 et T7 rejoués sur le build signé.
- Installation, mise à jour et désinstallation vérifiées sur une machine propre.
- Signature et sommes SHA-256 vérifiées sur les fichiers téléchargés depuis la release.

# Prototype technique · résultats (WCL-021)

Étape 4 du PRD : vérifier sur une vraie machine que le moteur d'entrée prévu par l'[ADR-001](../adr/ADR-001.md#prototype-technique-étape-4) tient. Code : [prototype/input-probe](../../prototype/input-probe/README.md). Rien n'est noté réussi sans mesure.

**Statut au 12 décembre 2026 : banc automatique passé, tests dans Minecraft à faire.** Le go ou no-go sur R2 dépend de T1 et T2, qui demandent de jouer.

## Conditions de mesure

| Élément | Valeur |
| --- | --- |
| Système | Windows 11 Famille 26H2, build 26300, `LowLevelHooksTimeout` non défini |
| Processeur | AMD Ryzen 9 7950X3D |
| Build | Release, Rust 1.100.1, cible `x86_64-pc-windows-gnu`, `windows-sys` 0.59 |
| Clics | Simulés par `wcl-bench` avec `SendInput`, marqués, envoyés vers sa propre fenêtre Win32 |
| Non couvert | Clics physiques, Minecraft, autres versions de Windows |

Un clic simulé est marqué « injecté » par Windows, et une fenêtre Win32 n'est pas Minecraft : ces mesures valident le mécanisme, pas la compatibilité.

## Réponses aux questions du PRD

| Question | Réponse mesurée | Reste à faire |
| --- | --- | --- |
| Détection des clics | Le hook voit chaque appui et chaque relâchement simulés : 100 000 sur 100 000. | Appuis physiques (test de détection ci-dessous). |
| Blocage réel | Oui, pour une fenêtre Win32 : un appui supprimé dans le hook n'arrive jamais (0 sur 10 en mode « tout bloquer », 702 reçus pour 702 transmis sur 100 000). | Minecraft : T1 et T2. |
| Compatibilité Minecraft | Non testée. | T1, T2, T6. |
| Performances | Temps dans le hook : p99 0,5 µs, max 82 µs. Mémoire du banc : 17 Mo. | Processeur et mémoire en jeu : T7. |
| Raw Input | **Raw Input voit les appuis supprimés par le hook** : 20 vus sur 20 envoyés, dont 15 bloqués. | Voir le constat 1. |
| Appui et relâchement | Les relâchements passent toujours : 100 000 sur 100 000, aucun bloqué. Après un appui bloqué, la fenêtre reçoit un relâchement seul. | Effet dans le jeu : T6. |

## Constats

### 1. Raw Input n'est pas filtré par le hook

Mesure (`wcl-bench block`, deux passages) : avec une limite de 5, sur 20 clics en 1 s, le hook en transmet 5, la fenêtre reçoit 5 appuis, et l'écouteur Raw Input du prototype en voit 20.

Conséquence : un jeu qui lirait ses boutons par Raw Input (`WM_INPUT`) ne serait pas limité. C'est exactement le risque R2. L'hypothèse de l'ADR (LWJGL 2 et GLFW lisent les boutons par `WM_*BUTTON*`) reste à prouver dans le jeu : T1 et T2 sont décisifs. Réserve : la mesure porte sur des clics injectés ; le test de détection ci-dessous refait la comparaison avec la vraie souris.

Côté positif, c'est ce qui permet au chien de garde de voir les appuis quand le hook ne les voit plus.

### 2. Un callback trop lent laisse passer l'appui

Mesure (`wcl-bench timeout`, mode « tout bloquer », callback qui dort 1,2 s) : Windows n'attend le hook qu'environ 310 ms (303 à 317 ms sur 33 essais), puis livre l'événement à la fenêtre. Les 3 appuis que le hook voulait bloquer sont arrivés.

Sur deux séries de 15 callbacks lents de suite, espacés de 1,7 s, Windows n'a **pas** retiré le hook sur ce build. Le retrait silencieux décrit par la documentation n'a donc pas été obtenu ; le risque observé est la fuite.

Conséquence pour le moteur (R1) : le hook ne doit jamais attendre. Le temps mesuré (p99,9 sous 5 µs) laisse une marge de plus de 60 000 fois, mais un thread du hook privé de processeur fuirait de la même façon. À prévoir dans le moteur : priorité haute du thread du hook, et un compteur des appels qui dépassent 200 ms, signalés comme décisions possiblement ignorées.

### 3. Le chien de garde réinstalle le hook en un peu plus d'une demi-seconde

Le retrait réel n'ayant pas été obtenu, il est simulé : le thread du hook appelle `UnhookWindowsHookEx` sans prévenir le reste du programme.

| Passage | Détection | Ancien hook | Nouveau hook |
| --- | --- | --- | --- |
| 1 | 550 ms | invalide (erreur 1404) | voit le clic de contrôle |
| 2 | 603 ms | invalide (erreur 1404) | voit le clic de contrôle |
| 3 | 518 ms | invalide (erreur 1404) | voit le clic de contrôle |

L'appui envoyé pendant le retrait atteint la fenêtre sans filtre : pendant environ une demi-seconde, la souris n'est pas limitée. Le chien de garde ne réagit qu'à un appui ; sans clic, rien n'est à filtrer.

Point à vérifier en T5 : un hook non élevé ne voit pas les clics destinés à une fenêtre élevée, alors que Raw Input les voit peut-être. Le chien de garde pourrait alors réinstaller le hook en boucle (toutes les 2 s). Le moteur devra se taire quand le premier plan est élevé.

### 4. Toolchain

`windows-sys` 0.60 et plus demandent `dlltool` sur la cible GNU, absent de la toolchain de rustup. Le prototype reste sur 0.59. Sans effet sur le moteur, compilé avec MSVC (WCL-009).

## Mesures détaillées

### Blocage (`wcl-bench block`)

| Cas | Appuis envoyés | Transmis par le hook | Appuis reçus | Relâchements reçus | Raw Input | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| Tout bloquer | 10 | 0 | 0 | 10 sur 10 | 10 | Réussi |
| Limite 5, lissage désactivé, 20 clics en 1 s | 20 | 5 | 5 | 20 sur 20 | 20 | Réussi |

Résultats identiques sur deux passages.

### T3 · Temps dans le hook (`wcl-bench latency`)

100 000 appuis et 100 000 relâchements, limite 18, lissage Standard, build release. Mesure QPC de l'entrée à la sortie du callback.

| Passage | p50 | p90 | p99 | p99,9 | Max | Au-delà de 1 ms |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 0,3 µs | 0,4 µs | 0,5 µs | 4,8 µs | 26 µs | 0 |
| 2 | 0,3 µs | 0,4 µs | 0,5 µs | 5,0 µs | 82 µs | 0 |

Verdict : **réussi** (p99 sous 1 ms). Le maximum du passage 2 dépasse le budget de 50 µs de l'ADR une fois sur 200 000, sans doute une préemption du thread. Cohérence vérifiée : appuis reçus par la fenêtre = appuis transmis, 0 relâchement perdu, 0 enregistrement perdu.

Le temps processeur du banc (21 s pour 41 s) vient de l'envoi des clics et de l'attente active du banc, pas du hook : il ne dit rien de T7.

### T4 · Hook lent et hook retiré (`wcl-bench timeout` et `removal`)

| Partie | Mesure | Verdict |
| --- | --- | --- |
| Callback de 1,2 s | Événement livré après 310 ms environ ; 3 appuis bloqués sur 3 ont fui ; hook non retiré en 15 essais | Constat (voir 2) |
| Retrait simulé | Réinstallé en 518 à 603 ms, de nouveau fonctionnel | Réussi sur le mécanisme |

Le critère complet de l'ADR (bandeau et notification) concerne l'interface : à vérifier dans le moteur.

## Tests manuels

À faire par toi, dans l'ordre. Les commandes se lancent depuis `prototype\input-probe` après `cargo build --release`. Le résumé s'affiche à l'arrêt (Ctrl+C ou `--duration`). Colle-moi le résumé de chaque test : je remplis les verdicts.

| Ordre | Test | Commande | Ce que tu fais | Réussi si |
| --- | --- | --- | --- | --- |
| 1 | Détection physique | `.\target\release\wcl-probe.exe --mode observe --scope global --duration 20` | 20 clics gauches lents n'importe où. | Hook : 20 appuis physiques. Raw Input : 20. |
| 2 | Raw Input et vraie souris | `.\target\release\wcl-probe.exe --mode block-all --scope global --duration 15` | Le clic gauche ne marche plus pendant 15 s (le clavier oui). Clique 10 fois sur le bureau. | Hook : 10 bloqués. La ligne Raw Input dit si la vraie souris passe aussi à travers. |
| 3 | **T1** · 1.8.9, go ou no-go | `.\target\release\wcl-probe.exe --mode block-all --duration 60` | Solo en 1.8.9 vanilla. Tape un bloc, un mob, ouvre l'inventaire. | Le bras ne bouge pas, rien n'est frappé ni cassé. Le clic redevient normal hors du jeu. Le résumé dit « reconnue comme Minecraft ». |
| 4 | T1 · limite | `.\target\release\wcl-probe.exe --limit 10 --smooth off --duration 60` | Lunar en 1.8.9, mod CPS affiché, butterfly sur un mob. | Le compteur du jeu ne dépasse jamais 10. Le résumé donne le nombre d'appuis bloqués. |
| 5 | **T2** · versions récentes | Mêmes commandes que 3 et 4 | 1.21 vanilla, une version 26.x, Lunar en version récente. | Même verdict. La liste « Fenêtres vues » donne la classe de chaque version. |
| 6 | T6 · relâchement seul | `.\target\release\wcl-probe.exe --limit 10 --right --duration 120` | Combat au butterfly, arc tendu puis relâché, glisser des objets dans l'inventaire. | Aucune action fantôme, aucun bouton qui reste enfoncé. |
| 7 | T7 · endurance | `.\target\release\wcl-probe.exe --limit 18 --quiet --duration 600` | 10 min de jeu normal avec butterfly. | Processeur sous 1 %, mémoire sous 40 Mo, 0 réinstallation, 0 enregistrement perdu. |
| 8 | T5 · jeu élevé | `.\target\release\wcl-probe.exe --mode block-all --duration 60` (non élevé) | Minecraft lancé en administrateur. | Note l'état « élevé », le nombre de réinstallations et l'écart Raw Input. |
| 9 | T8 · cohabitation | Commande de T7, 3 min | Ton logiciel de souris, overlay Discord, OBS. Note toute alerte de Defender. | Mêmes chiffres qu'en T7, aucune alerte. |
| 10 | T9 · debounce | `.\target\release\wcl-probe.exe --limit 20 --smooth off --debounce N --duration 20` pour N = 0, 2, 4, 6, 8, 10 | 10 s de butterfly puis 10 s de minage en maintenant le clic. | Le minage ne se coupe pas. Le résumé donne les rebonds coupés par seuil. |

Si le processus de ta version n'est pas reconnu comme Minecraft (ligne « reconnue comme Minecraft » absente), ajoute `--scope global` et dis-le-moi : la liste des clients est à compléter.

T10 (clics par tick, comptés par le serveur) et la version stricte de T1 (coups comptés par un plugin) demandent un serveur Paper local et un plugin : à préparer ensemble, rien n'est téléchargé sans ton accord.

## Verdicts

| Test | Statut | Mesure |
| --- | --- | --- |
| Blocage, fenêtre Win32 | Réussi | 0 appui bloqué reçu, relâchements tous reçus |
| T1 · 1.8.9 | Non testé | — |
| T2 · versions récentes | Non testé | — |
| T3 · temps dans le hook | Réussi | p99 0,5 µs, max 82 µs, 0 au-delà de 1 ms |
| T4 · hook lent | Constat | Fuite après 310 ms environ, pas de retrait observé |
| T4 · chien de garde | Réussi (retrait simulé) | Réinstallé en 518 à 603 ms |
| T5 · jeu élevé | Non testé | — |
| T6 · relâchement seul | Non testé | Relâchements tous transmis sur fenêtre Win32 |
| T7 · endurance | Non testé | — |
| T8 · cohabitation | Non testé | — |
| T9 · debounce | Non testé | Logique couverte par les tests unitaires |
| T10 · clics par tick | Non testé | Demande le serveur de test |

La compatibilité universelle n'est pas promise : une version ou un client ne passe à « compatible » qu'après T1 ou T2 sur cette combinaison.

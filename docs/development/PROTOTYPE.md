# Prototype technique · résultats (WCL-021)

Étape 4 du PRD : vérifier sur une vraie machine que le moteur d'entrée prévu par l'[ADR-001](../adr/ADR-001.md#prototype-technique-étape-4) tient. Code : [prototype/input-probe](../../prototype/input-probe/README.md). Rien n'est noté réussi sans mesure.

**Statut au 12 décembre 2026 : banc automatique passé ; en jeu, blocage et limite validés sur Lunar 1.8.9 ; R2 confirmé sur Minecraft 26.2** : en jeu, curseur capturé, les clics bloqués par le hook arrivent quand même. Décision du 12 décembre 2026 : la V1 vise la 1.8.9 et la 1.7.10 ; les versions récentes sont hors V1 et ne sont plus testées. 1.8.9 vanilla et 1.7.10 sont présumées compatibles comme Lunar 1.8.9 (même LWJGL 2, même classe de fenêtre), sans test propre.

**Étape 4 close le 12 décembre 2026.** T5 à T10 ont été reportés sur la vraie application (ticket WCL-035) et passés sur le build final les 12 et 13 décembre 2026, sauf T10 : résultats dans [TESTING.md](TESTING.md#tests-en-jeu-du-build-final-wcl-035). Le protocole ci-dessous reste valable avec `wcl-probe`.

> **Historique.** Ces mesures portent sur l'algorithme du prototype (lissage). Il a été remplacé le 22 décembre 2026 : l'algorithme actuel est dans [CPS_ALGORITHM.md](../architecture/CPS_ALGORITHM.md).

## Conditions de mesure

| Élément | Valeur |
| --- | --- |
| Système | Windows 11 Famille 26H2, build 26300, `LowLevelHooksTimeout` non défini |
| Processeur | AMD Ryzen 9 7950X3D |
| Build | Release, Rust 1.100.1, cible `x86_64-pc-windows-gnu`, `windows-sys` 0.59 |
| Banc | Clics simulés par `wcl-bench` avec `SendInput`, marqués, envoyés vers sa propre fenêtre Win32 |
| En jeu | Souris réelle, monde solo : Lunar Client en 1.8.9 (Java 17 fourni par Lunar, fenêtre `LWJGL`) ; Minecraft 26.2 vanilla (LWJGL 3.4.1 snapshot, GLFW 3.5.0, fenêtre `GLFW30`) |
| Non couvert | 1.8.9 vanilla, 1.7.10, autres versions de Windows |

Un clic simulé est marqué « injecté » par Windows, et une fenêtre Win32 n'est pas Minecraft : les mesures du banc valident le mécanisme, celles en jeu la compatibilité de la version testée.

## Réponses aux questions du PRD

| Question | Réponse mesurée | Reste à faire |
| --- | --- | --- |
| Détection des clics | Le hook voit chaque appui et chaque relâchement, simulés (100 000 sur 100 000) comme physiques (autant que Raw Input sur 5 sessions, 0 d'écart). | — |
| Blocage réel | Oui. Fenêtre Win32 : un appui supprimé n'arrive jamais. **Lunar 1.8.9** : 292 appuis bloqués sur 292, ni coup, ni bloc cassé, ni objet pris. | 1.8.9 vanilla et 1.7.10 : T1, T2. |
| Compatibilité Minecraft | Lunar 1.8.9 : blocage et limite fonctionnent. **26.2 : incompatible en jeu**, le blocage ne marche que dans les menus. Détection de la fenêtre correcte sur les deux. | 1.8.9 vanilla et 1.7.10 : T1, T2. Relâchement seul : T6. Versions récentes hors V1. |
| Performances | Temps dans le hook : p99 0,5 µs au banc, 1,2 µs en jeu au plus. En jeu : 0,1 à 0,5 % d'un cœur, 7,5 à 8,4 Mo. | Session de 10 min : T7. |
| Raw Input | **Raw Input voit les appuis supprimés par le hook**, simulés comme physiques. Lunar 1.8.9 lit ses boutons par les messages fenêtre : le blocage y fonctionne. 26.2 les lit autrement quand le curseur est capturé : le blocage échoue. | Chaque version : T1, T2. |
| Appui et relâchement | Les relâchements passent toujours : 100 000 sur 100 000, aucun bloqué. Après un appui bloqué, la fenêtre reçoit un relâchement seul. | Effet dans le jeu : T6. |

## Constats

### 1. Raw Input n'est pas filtré par le hook

Mesure (`wcl-bench block`, deux passages) : avec une limite de 5, sur 20 clics en 1 s, le hook en transmet 5, la fenêtre reçoit 5 appuis, et l'écouteur Raw Input du prototype en voit 20.

Confirmé avec la vraie souris : en mode « tout bloquer » dans Lunar 1.8.9, Raw Input a compté 532 appuis gauches, autant que le hook, dont les 292 bloqués.

Conséquence : un jeu qui lirait ses boutons par Raw Input (`WM_INPUT`) ne serait pas limité. C'est exactement le risque R2. Lunar 1.8.9 ne le fait pas (le blocage y fonctionne) ; chaque autre version reste à vérifier par T1 et T2.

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

### 4. Le lissage retirait des clics sous la limite

Mesure en jeu (limite 18, lissage Standard, butterfly qui ne dépasse jamais 18 CPS) : 48 appuis bloqués sur 489, dont 46 par la règle du demi-tick. Deux doigts frappent souvent à moins de 25 ms d'écart : le second clic était supprimé alors que le joueur respectait la limite.

Décision (12 décembre 2026, ADR D3 révisée) : le lissage n'agit qu'à partir de N − 3 appuis transmis dans la seconde. Rejoués dans la nouvelle règle, les mêmes clics passent à 99,6 % (487 sur 489, contre 441 en jeu avec l'ancienne). Au-dessus de la limite, le lissage garde son effet : voir les tests de limite ci-dessous.

### 5. R2 confirmé sur Minecraft 26.2

En mode « tout bloquer », le hook a supprimé les 197 appuis faits dans la fenêtre de 26.2 (Raw Input en compte autant). Pourtant, en jeu, le bloc casse, le bras bouge et les mobs sont frappés. Dans l'inventaire, curseur visible, les clics sont bien bloqués.

Lecture : quand le curseur est capturé, 26.2 (GLFW 3.5.0) lit ses boutons par un chemin que le hook ne filtre pas, très probablement Raw Input, que le constat 1 montre intact. C'est une hypothèse : le mécanisme exact n'est pas prouvé, l'effet l'est.

Conséquence, prévue par l'ADR pour R2 : sans driver, la V1 ne peut pas limiter cette version. Décision (12 décembre 2026) : la V1 vise la 1.8.9 et la 1.7.10, les joueurs de Wildya y jouant presque tous. Les fenêtres GLFW sont signalées comme non prises en charge.

### 6. Toolchain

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
| Callback de 1,2 s | Événement livré après 310 ms environ ; 3 appuis bloqués sur 3 ont fui ; hook non retiré en 30 essais | Constat (voir 2) |
| Retrait simulé | Réinstallé en 518 à 603 ms, de nouveau fonctionnel | Réussi sur le mécanisme |

Le critère complet de l'ADR (bandeau et notification) concerne l'interface : à vérifier dans le moteur.

## Tests en jeu

Lunar Client 1.8.9, monde solo, souris réelle, périmètre « Minecraft uniquement ». Chaque session dure 2 à 3 minutes ; le joueur alterne jeu et pauses. Le rejeu hors ligne des mêmes clics dans l'algorithme retrouve exactement les décisions prises en jeu.

### T1 · Blocage (« tout bloquer »)

| Mesure | Résultat |
| --- | --- |
| Fenêtre détectée | `javaw.exe` de Lunar, classe `LWJGL`, reconnue comme Minecraft ; filtrage coupé hors du jeu |
| Appuis dans le jeu | 292, tous bloqués, jusqu'à 17 par seconde |
| Observé par le joueur | Le bras ne bouge pas, aucun bloc cassé, aucun objet pris dans l'inventaire |
| Relâchements | 557 vus, 0 bloqué |
| Raw Input | 532 appuis gauches vus, comme le hook (écart 0) |

Verdict : **réussi sur Lunar 1.8.9**. La version stricte de T1 (coups comptés par un plugin serveur) reste à faire.

### T2 · Minecraft 26.2 (« tout bloquer »)

| Mesure | Résultat |
| --- | --- |
| Fenêtre détectée | `javaw.exe`, classe `GLFW30`, reconnue comme Minecraft |
| Appuis dans le jeu | 197, tous supprimés par le hook, jusqu'à 17 par seconde |
| Observé en jeu, curseur capturé | Le bloc casse, le bras bouge, les mobs sont frappés : **les clics arrivent** |
| Observé dans l'inventaire, curseur visible | Impossible de prendre un objet : les clics sont bloqués |
| Raw Input | 198 appuis gauches vus, comme le hook (écart 0) |

Verdict : **échoué en jeu**, réussi dans les menus. Voir le constat 5.

### Limite et lissage

« Pause » : écart entre deux appuis transmis quand au moins un appui a été bloqué entre eux.

| Session | Pic d'entrée | Pic transmis sur 1 s | Appuis transmis | Raisons des blocages | Pause, 95e centile | Pause max | Ressenti |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Limite 10, sans lissage | 16 CPS | 10 | 508 sur 638 | Limite 130 | 329 ms | 418 ms | L'épée s'arrête par moments |
| Limite 10, Standard (ancienne règle) | 17 CPS | 10 | 375 sur 501 | Limite 81, même tick 15, rafale 30 | 192 ms | 218 ms | Beaucoup moins de coupures |
| Limite 18, Standard (ancienne règle) | 18 CPS | 17 | 441 sur 489 | Même tick 46, rafale 2 | — | — | Joueur sous la limite : constat 4 |
| Limite 12, Standard (nouvelle règle) | 19 CPS | 12 | 296 sur 373 | Limite 24, même tick 33, rafale 20 | 171 ms | 194 ms | L'épée ne s'arrête pas |

La limite n'a jamais été dépassée. Sur les mêmes clics sans lissage, les pauses auraient été plus longues : 95e centile à 290 ms (limite 10) et 203 ms (limite 12).

Le joueur ne dépasse pas 19 CPS : la limite 18 au-dessus de la limite n'a pas pu être testée en jeu. La limite 12 en tient lieu (même rapport entre vitesse de clic et limite qu'un butterfly à 25 CPS limité à 18). Un vrai butterfly rapide, ou le banc Arduino de l'ADR, reste à passer.

### Coût en jeu

| Session | Processeur (un cœur) | Mémoire | Temps dans le hook, p99 | Réinstallations | Enregistrements perdus |
| --- | --- | --- | --- | --- | --- |
| Tout bloquer, 3 min | 0,49 % | 8,4 Mo | 1,0 µs | 0 | 0 |
| Limite 10, 3 min | 0,45 % | 7,5 Mo | 1,2 µs | 0 | 0 |
| Limite 12, 2 min | 0,09 % | 8,3 Mo | 1,0 µs | 0 | 0 |

Sessions courtes : ce n'est pas encore T7 (10 min de jeu continu).

## Tests manuels

À faire par toi, dans l'ordre. Les commandes se lancent depuis `prototype\input-probe` après `cargo build --release`. Le résumé s'affiche à l'arrêt (Ctrl+C ou `--duration`). Colle-moi le résumé de chaque test : je remplis les verdicts.

| Ordre | Test | Commande | Ce que tu fais | Réussi si |
| --- | --- | --- | --- | --- |
| 1 | Détection physique | `.\target\release\wcl-probe.exe --mode observe --scope global --duration 20` | 20 clics gauches lents n'importe où. | Hook : 20 appuis physiques. Raw Input : 20. |
| 2 | Raw Input et vraie souris | `.\target\release\wcl-probe.exe --mode block-all --scope global --duration 15` | Le clic gauche ne marche plus pendant 15 s (le clavier oui). Clique 10 fois sur le bureau. | Hook : 10 bloqués. La ligne Raw Input dit si la vraie souris passe aussi à travers. |
| 3 | **T1** · 1.8.9, go ou no-go | `.\target\release\wcl-probe.exe --mode block-all --duration 60` | Solo en 1.8.9 vanilla. Tape un bloc, un mob, ouvre l'inventaire. | Le bras ne bouge pas, rien n'est frappé ni cassé. Le clic redevient normal hors du jeu. Le résumé dit « reconnue comme Minecraft ». |
| 4 | T1 · limite | `.\target\release\wcl-probe.exe --limit 10 --smooth off --duration 60` | Lunar en 1.8.9, mod CPS affiché, butterfly sur un mob. | Le compteur du jeu ne dépasse jamais 10. Le résumé donne le nombre d'appuis bloqués. |
| 5 | **T2** · 1.7.10 | Mêmes commandes que 3 et 4 | 1.7.10 vanilla, puis tout autre client 1.8.9 utilisé sur Wildya. | Même verdict. La liste « Fenêtres vues » doit montrer la classe `LWJGL`. |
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
| T1 · Lunar 1.8.9 | Réussi | 292 appuis bloqués sur 292, rien en jeu ; limite jamais dépassée |
| T1 · 1.8.9 vanilla | Présumé réussi, non testé | Même LWJGL 2 que Lunar 1.8.9 |
| T2 · 26.2 | Échoué | En jeu, les clics passent malgré le hook ; menus bloqués |
| T2 · 1.7.10 | Présumé réussi, non testé | Même LWJGL 2 que Lunar 1.8.9 |
| T2 · 1.21 et plus | Hors V1 | Non testé |
| T3 · temps dans le hook | Réussi | p99 0,5 µs, max 82 µs, 0 au-delà de 1 ms |
| T4 · hook lent | Constat | Fuite après 310 ms environ, pas de retrait observé |
| T4 · chien de garde | Réussi (retrait simulé) | Réinstallé en 518 à 603 ms |
| T5 · jeu élevé | Réussi (WCL-035) | Aucun clic du jeu élevé vu, alerte affichée ; après relance du limiteur en administrateur, limite tenue |
| T6 · relâchement seul | Réussi (WCL-035) | Gauche et droit, limite 10 : relâchements tous transmis, aucun problème en jeu |
| T7 · endurance | Réussi sur 2 min (WCL-035) | Fenêtre fermée : 0,5 % d'un cœur, 5 Mo, 0 réinstallation ; 10 min au repos dans WCL-034 |
| T8 · cohabitation | Réussi sur 2 min (WCL-035) | Logiciels habituels du joueur ouverts : rien d'anormal, aucune alerte |
| T9 · debounce | Partiel (WCL-035) | Minage jamais coupé ; à 10 ms, 3 % des appuis butterfly coupés ; une seule souris, un seul seuil |
| T10 · clics par tick | Non passé | Demande le serveur de test |

La compatibilité universelle n'est pas promise : une version ou un client ne passe à « compatible » qu'après T1 ou T2 sur cette combinaison.

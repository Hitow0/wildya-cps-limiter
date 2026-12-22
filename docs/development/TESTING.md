# Stratégie de test

> Ce document dit ce qui est testé et comment. Les résultats ne sont jamais écrits avant d'avoir été mesurés.

## Niveaux

| Niveau | Cible | Outil | Où |
| --- | --- | --- | --- |
| Unitaire | Règles de `cps-engine` | `cargo test` | CI, trois systèmes |
| Propriétés | Garanties de `cps-engine` sur des flux aléatoires | `proptest` | CI |
| Simulation | Vrais clics et flux synthétiques rejoués dans le moteur | Tests Rust, clics de référence dans `tests/data` | CI |
| Intégration Windows | Installation et retrait du hook, chien de garde, cycle de vie | Tests Rust sur runner Windows | CI |
| Intégration Linux | Souris créées par uinput, serveur X virtuel | Tests Rust sur runner Ubuntu | CI |
| Compilation et logique macOS | Reconnaissance du jeu, réglages, hôte | Tests Rust sur runner macOS | CI |
| Interface | Composants et états | Vitest, Testing Library | CI |
| Banc physique | Blocage effectif en jeu, latence, compatibilité | Banc décrit ci-dessous | Manuel, avant chaque release |

## Propriétés de `cps-engine`

Vérifiées par proptest (`crates/cps-engine/tests/properties.rs`), 2000 flux aléatoires par propriété : rebonds, butterfly, rafales, pauses, deux boutons, changements de mode, de limite et de debounce en cours de flux.

1. Smart CPS : tant que le joueur n'a pas dépassé sa limite sur la dernière seconde, aucun appui n'est retiré.
2. Smart CPS : un appui n'est retiré que si un autre a été transmis dans les 200 ms d'avant, ou si 20 sont déjà passés dans la seconde.
3. Smart CPS : un appui transmis laisse au plus N transmis dans sa seconde, ou 20 s'il fallait garder l'épée en mouvement.
4. Chaque relâchement est transmis.
5. Une décision ne dépend que des événements passés (rien n'est retardé ni révisé).
6. Debounce : un appui est retiré si et seulement si le front précédent date de moins de l'écart choisi.

## Tests unitaires de référence

Les exemples de [CPS_ALGORITHM.md](../architecture/CPS_ALGORITHM.md#exemples) sont des tests. D'autres vérifient chaque limite de 10 à 18 à chaque cadence régulière de 11 à 40 CPS (aucun trou de 300 ms), la cadence tenue sur 20 s, un butterfly au-dessus de la limite (jamais moins de 16 transmis à la limite 18) et le passage de Debounce à Smart CPS. `tests/real_clicks.rs` rejoue de vrais clics, à vitesse réelle et accélérés.

## Intégration Windows

Tests automatiques de `crates/mouse-input` sous Windows. Sauf les deux derniers, aucun ne touche à la souris :

- **Chemin du callback** : la fonction appelée par le callback reçoit des messages fabriqués (appuis, relâchements, mouvements, molette, drapeau `LLMHF_INJECTED`). Vérifié : mouvements, molette et boutons latéraux non examinés ; bouton non limité ou hors périmètre transmis sans être compté ; injecté transmis, non compté, signalé ; relâchement jamais supprimé ; réglages publiés lus à l'événement suivant.
- **Aucune allocation** : un allocateur de test compte les allocations du thread pendant 6000 événements (rebonds, limite, injectés). Le test échoue bien si une allocation est ajoutée au callback.
- **Cycle de vie** : vrai hook installé, deuxième démarrage refusé, remise à zéro traitée par le thread du hook, arrêt, redémarrage. Chaque transition du diagramme d'[OVERVIEW.md](../architecture/OVERVIEW.md#cycle-de-vie-du-moteur) est testée dans l'hôte (`lifecycle_follows_the_diagram`).
- **Sortie de veille** : une notification de reprise remet le moteur à zéro sur le thread du hook ; une mise en veille ne touche à rien.
- **Chien de garde** : règle des 500 ms, délai de 2 s entre réinstallations, inaction quand la fenêtre est hors d'atteinte.
- **Plantage simulé** (`tests/crash.rs`) : un processus enfant installe le vrai hook puis meurt d'un `abort`, comme un `panic` en release. Un hook témoin, installé avant celui de l'enfant, chronomètre un déplacement injecté sur place. Enfant vivant : le déplacement arrive aussitôt. Enfant suspendu : il n'arrive plus, preuve que le hook de l'enfant est sur le chemin de la souris. Après le plantage : il arrive aussitôt, le hook a été retiré par Windows. Un objet de travail tue l'enfant si le test s'interrompt.
- **Clics injectés de bout en bout** (`tests/injected.rs`) : le test crée sa propre fenêtre, toujours au-dessus et sans activation, y place le curseur et envoie trois clics par `SendInput`, en périmètre global avec une limite de 1. Vérifié : les trois appuis arrivent à la fenêtre (transmis), aucun n'est décidé par le moteur (non comptés, sinon le deuxième serait supprimé), les appuis et relâchements sont signalés injectés, et le périmètre ne prend pas la fenêtre du test pour le premier plan. Aucun clic n'est envoyé si la fenêtre n'est pas sous le curseur ; le curseur est remis à sa place. Contrôle : le test échoue si le moteur compte les clics injectés (1 appui reçu sur 3) ou si le périmètre croit l'événement de premier plan.

Les deux derniers tests déplacent ou gèlent la souris un instant : ignorés par défaut, ils tournent dans une étape à part de la CI Windows (`cargo test -p mouse-input -- --ignored`), où `WCL_REQUIRE_INPUT=1` change l'absence d'entrée souris en échec plutôt qu'en faux succès.

Le blocage de vrais appuis, qu'aucun logiciel ne peut produire, se vérifie sur le banc physique et en jeu (T1, T2).

## Intégration Linux

- **Vraies souris du noyau** (`real_devices_lose_only_the_refused_presses`) : le test crée une souris par uinput, démarre l'écoute, envoie des clics et lit ce qui sort de la copie filtrée. Vérifié : seuls les appuis refusés manquent, les relâchements et les mouvements passent. Il demande `/dev/uinput` ; `WCL_REQUIRE_UINPUT=1`, mis par la CI, change son absence en échec plutôt qu'en faux succès.
- **Fenêtre au premier plan** (`the_active_window_is_followed`) : sur un serveur X virtuel (`xvfb-run`), la fenêtre active est lue et reconnue. `WCL_REQUIRE_X11=1` la rend obligatoire de même.
- **Trames** : un appui retiré disparaît de sa trame, le reste garde son ordre.

En local : `xvfb-run -a cargo test --workspace`.

## macOS

La CI compile et teste le code commun, la lecture de la ligne de commande et l'hôte, puis construit l'application universelle. Le filtrage lui-même demande l'autorisation Accessibilité, qu'une machine de CI n'a pas : il reste à vérifier à la main.

## Interface

Vitest, sur un hôte simulé (`FakeHost`) : statut et interrupteur, CPS et graphe, modes et leur réglage, avertissement au-delà de 20 CPS, zone d'essai, raison au survol, bandeaux, paramètres.

## Banc physique

- Clics physiques reproductibles : une carte Arduino Leonardo vue comme souris USB, donc non marquée « injectée ».
- Serveur Paper local avec un plugin qui journalise les coups reçus par seconde, par tick et par joueur.
- Windows 10 22H2 et Windows 11 à jour, en machine réelle (pas de machine virtuelle pour les mesures de latence).
- Journal CSV horodaté QPC côté application, comparé ligne à ligne au journal du serveur.

Les journaux bruts restent hors du dépôt ; seuls les résultats agrégés et le protocole vont dans la documentation.

## Prototype technique (WCL-021)

Les tests T1 à T10 de l'[ADR-001](../adr/ADR-001.md#prototype-technique-étape-4) sont passés par un binaire Rust sans interface, avant tout développement du moteur. Chaque test donne un verdict écrit : réussi, échoué ou non concluant, avec les mesures. Code dans [prototype/input-probe](../../prototype/input-probe/README.md), résultats et protocole des tests en jeu dans [PROTOTYPE.md](PROTOTYPE.md). Étape close le 12 décembre 2026 : T5 à T10 ont été reportés sur le build final, voir [Tests en jeu du build final](#tests-en-jeu-du-build-final-wcl-035).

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

## Linux et macOS : à vérifier à la main

Rien ici n'a encore été passé. Une case se coche avec le système, le bureau et le client utilisés.

| Vérification | Linux X11 | Linux Wayland | macOS |
| --- | --- | --- | --- |
| Autorisation donnée depuis le bandeau, sans redémarrer | à tester | à tester | à tester |
| 1.8.9 détectée, seule et en plein écran | à tester | à tester | à tester |
| Limite 10, cadence au-dessus : le compteur du jeu suit, l'épée ne s'arrête pas | à tester | à tester | à tester |
| Sensibilité et accélération identiques avec et sans limiteur | à tester | à tester | sans objet |
| Quitter pendant une partie : la souris marche, aucun bouton enfoncé | à tester | à tester | à tester |
| Souris débranchée puis rebranchée en jeu | à tester | à tester | à tester |
| Mise à jour automatique | à tester (AppImage) | à tester (AppImage) | à tester |

## Performance

> Ces mesures datent d'avant la refonte de l'interface et du Smart CPS (22 décembre 2026). Elles portent sur Windows et sont à refaire.

| Mesure | Cible | Méthode |
| --- | --- | --- |
| Temps dans le hook, p99 | < 1 ms | QPC à l'entrée et à la sortie, 100 000 appuis, build release |
| Processeur, fenêtre fermée | < 1 % | 10 min, compteurs de processus Windows |
| Mémoire, fenêtre fermée | < 40 Mo | Idem, jeu de travail privé |
| Rafraîchissement de l'interface | 30 images/s stables | WebView2 du build release, DevTools (`requestAnimationFrame`, tâches longues) |

### Mesures du 12 décembre 2026 (WCL-034)

Machine : AMD Ryzen 9 7950X3D (16 cœurs, 32 threads), 64 Go, Windows 11 Famille build 26300, WebView2 158.0.4370.61, écran à 164 Hz. Une machine rapide : sur un portable modeste, les pourcentages de processeur seront plus élevés. Un jeu (Rocket League) tournait pendant la seconde moitié de la mesure fenêtre fermée et pendant les mesures de l'interface : des conditions proches du jeu, pas une machine au repos. Build release (`npm run tauri build -- --no-bundle`). Les pourcentages de processeur sont donnés pour **un cœur** ; sur cette machine, la part de toute la machine est 32 fois plus petite.

| Mesure | Résultat | Verdict |
| --- | --- | --- |
| Coût de la décision (`decision_cost`, 3 passages) | 200 000 appels, butterfly autour de 25 CPS, limite 18, lissage Standard : p50 et p99 ≤ 0,1 µs (résolution de l'horloge), p99,9 0,3 µs, max 7 à 12 µs, aucun au-delà de 1 ms | Réussi |
| Processeur, fenêtre fermée, 10 min au repos | 0,27 % d'un cœur en moyenne, 0,64 % sur la pire minute | Réussi |
| Mémoire, fenêtre fermée, 10 min au repos | Jeu de travail privé 4,7 à 4,9 Mo, octets privés 7,3 à 7,6 Mo ; handles 363 à 373, threads 43 à 52 ; aucune dérive (moyenne des deux moitiés : 7,38 et 7,39 Mo) | Réussi |
| Démarrage caché (Windows, « Lancer minimisé ») | 1 processus, 2,3 Mo, aucun WebView2 | Réussi |
| Interface au repos, tableau de bord | 165 images/s (rythme de l'écran), 31 mises à jour par seconde, image la plus longue 6,4 ms, aucune tâche longue | Réussi |
| Interface sous charge simulée, 60 s | 25 CPS limités à 18, un instantané toutes les 1/30 s : tableau de bord et Clics à 165 images/s, image la plus longue 6,4 ms, aucune image au-delà de 33 ms, aucune tâche longue | Réussi |

Le coût de la décision est mesuré autour de la fonction que le callback appelle, avec des messages fabriqués, en boucle : caches chauds, donc une borne basse. Le temps dans le vrai hook se lit maintenant dans les totaux de session (`totals.hook` : appels, p50, p99, max, au-delà de 1 ms et de 200 ms), sans l'afficher ; relevé en jeu sur le build final (WCL-035) : p99 2 µs, max 35 µs, aucun appel au-delà de 1 ms. Le prototype y avait mesuré p99 1,0 à 1,2 µs.

La charge de l'interface vient d'une page de mesure temporaire, jamais commitée : la vraie interface, construite en production, avec un hôte simulé qui pousse un butterfly de 25 CPS. Elle est ouverte dans la WebView du build release.

Ce que les mesures ont changé :

- **Fenêtre créée à l'ouverture seulement.** Tauri créait la fenêtre au lancement, cachée : un démarrage caché gardait 6 processus WebView2 et 107 Mo pour une fenêtre jamais ouverte. Elle n'est plus créée qu'à son ouverture.
- **Timeline par translation.** Chaque barre était replacée à chaque image : 250 barres sur la page Clics, 30 fois par seconde. Les barres sont maintenant placées une fois, et seul leur ruban se déplace. Processeur de WebView2 sous charge : de 48 à 41 % d'un cœur sur le tableau de bord, de 43 à 30 % sur la page Clics.

Coût restant, fenêtre ouverte : au repos, 0,2 % d'un cœur pour l'application et 13 % pour WebView2, 107 Mo en tout. Sous charge, 30 à 41 % d'un cœur et 190 Mo. L'interface tient ses images, mais elle n'est pas gratuite : en jeu, mieux vaut la fermer (l'application continue dans la zone de notification). Ce coût n'est pas une cible de la V1 ; il reste à réduire.

## Tests en jeu du build final (WCL-035)

> Passés avec l'ancien algorithme (lissage, limites sous 10 CPS, debounce de 0 à 10 ms). T1, T6 et T9 sont à refaire avec Smart CPS et Debounce.

Passés les 12 et 13 décembre 2026 sur le build release de `develop`, sur la machine des mesures WCL-034, avec Lunar Client 1.8.9 (2.23.36) en monde solo et une seule souris, la sienne. Le joueur alterne jeu et pauses. Pendant les tests, un script lit les décisions du moteur par le canal de l'interface (port de débogage de WebView2, build de test seulement) : appuis, raisons, pics, pauses. Mêmes définitions que dans [PROTOTYPE.md](PROTOTYPE.md#limite-et-lissage).

| Test | Réglages | Mesures | Ressenti du joueur | Verdict |
| --- | --- | --- | --- | --- |
| T1 · limite | Limite 5, sans lissage | 167 appuis, 68 transmis, 99 bloqués par la limite ; pic d'entrée 19, pic transmis sur 1 s : 5, jamais au-dessus ; jeu détecté avant le premier clic ; temps dans le hook p99 2 µs, max 11 µs | 5 CPS au plus sur le compteur du jeu | Réussi |
| T5 · jeu élevé | Limite 5, sans lissage | Jeu élevé au premier plan : aucun appui vu par le hook, 16 CPS dans le jeu ; statut « hors de portée » affiché. Après la relance du limiteur en administrateur : 5 CPS au plus | Alerte visible, relance acceptée par Windows | Réussi après deux corrections |
| T6 · relâchement seul | Limite 10, gauche et droit, sans lissage, 3 min 45 | Gauche : 705 appuis, 552 transmis, 153 bloqués, pic transmis 10. Droit : 103 appuis, 93 transmis, pic transmis 10. Tous les relâchements transmis. Pause : 95e centile 402 ms, max 1,5 s | Aucun problème ; l'épée s'arrête par moments (limite 10 sans lissage) | Réussi |
| T7 · endurance | Limite 18, lissage fort, fenêtre fermée, 2 min | Processeur 0,50 % d'un cœur ; jeu de travail privé 5,1 à 5,2 Mo, octets privés 7,8 Mo, handles 372 constants ; 457 appuis, pic 18 ; hook p99 2 µs, max 35 µs, aucun au-delà de 1 ms ; 0 réinstallation, 0 enregistrement perdu | — | Réussi sur 2 min |
| T8 · cohabitation | Comme T7, logiciels habituels du joueur ouverts | Réouverture de la fenêtre par le menu de la zone de notification sans gel | Rien d'anormal, aucune alerte | Réussi sur 2 min |
| T9 · debounce | Limite 20, sans lissage, debounce 10 ms, 80 s | 255 appuis, 247 transmis, 8 coupés par le debounce : chacun 7 à 10 ms après le relâchement précédent, mais 22 à 51 ms après l'appui précédent | Minage jamais coupé ; aucune différence sentie entre 0 et 10 ms | Partiel |
| T10 · clics par tick | — | Demande un serveur Paper local et un plugin | — | Non passé |

T7 a duré 2 minutes au lieu de 10 : le joueur l'a jugé suffisant (décision du 13 décembre 2026). Le coût sur 10 minutes vient des mesures WCL-034, fenêtre fermée, avec un jeu ouvert pendant la seconde moitié : 0,27 % d'un cœur, aucune dérive de la mémoire.

T9 n'a été passé qu'à 10 ms, avec une seule souris. Les 8 appuis coupés sont des appuis butterfly, pas des rebonds : 22 à 51 ms après l'appui précédent, c'est le rythme de deux doigts, et un doigt peut reposer le bouton moins de 10 ms après que l'autre l'a relâché. Un debounce haut coupe donc de vrais clics : ici 3 %, trop peu pour être senti. Ça confirme le risque noté dans l'ADR (D11) et le réglage par défaut à 0 ms. Les seuils intermédiaires, d'autres souris et une souris qui rebondit vraiment restent à mesurer.

Ce que les tests ont corrigé :

- **Jeu détecté au lancement.** Au lancement de Lunar, Windows annonce le changement de premier plan avant que la fenêtre du jeu le prenne vraiment. Le jeu restait non détecté, et donc non limité, jusqu'au changement de fenêtre suivant. Le premier plan est maintenant relu toutes les 100 ms (PR #72).
- **Gel de l'application.** Ouvrir la fenêtre par le menu de la zone de notification pouvait la figer (« Ne répond pas »). En cause : un interblocage entre le rafraîchissement de l'icône et le menu. Le rafraîchissement passe maintenant par le thread principal (PR #72).
- **Alerte « jeu en administrateur ».** Elle disparaissait dès que le joueur passait sur le limiteur, donc son bouton de relance était inaccessible. Elle reste maintenant tant que le jeu élevé tourne (PR #73).
- **Réglages après la relance.** La relance en administrateur appliquait la limite par défaut des Préférences au milieu de la partie. Elle reprend maintenant les réglages en cours (PR #73). C'est vérifié sur le build release par une relance sans UAC (`--relaunched-from`) et par un test unitaire. La relance complète n'a pas été rejouée en jeu après la correction.
- **Version du jeu.** Lunar recrée sa fenêtre au lancement, d'abord sans titre, et la version restait inconnue. Elle est maintenant relue tant qu'elle manque (PR #73).

Restent à faire : Windows 10 22H2, un autre client 1.8.9, T10 et la version stricte de T1 (coups comptés par un plugin sur un serveur Paper local).

## Mise à jour signée (WCL-040)

Passée le 13 décembre 2026 sous Windows 11 avec deux builds release, 0.1.0 et 0.1.1. Ils sont installés par l'installeur NSIS et signés par une clé jetable, jamais versionnée. Un serveur local (`127.0.0.1`, build de test seulement) remplace GitHub. Un script pilote l'application par le port de débogage de WebView2 ; le serveur note chaque requête.

| Cas | Attendu | Résultat |
| --- | --- | --- |
| Installeur modifié d'un octet | Refusé, pas de bandeau | « Téléchargement refusé : The signature verification failed » ; aucune mise à jour annoncée |
| Manifeste annonçant 0.1.2 pour un installeur signé 0.1.1 | Refusé (`requireSignedVersion`) | Refusé : version signée 0.1.1, version annoncée 0.1.2 ; aucune mise à jour annoncée |
| Manifeste valide, limite à 12 | Bandeau « Mise à jour 0.1.1 prête », installeur téléchargé | Conforme |
| « Redémarrer maintenant » | Installation, relance avec la fenêtre et la limite 12 | Relancé en 2 s ; registre et exécutable en 0.1.1 ; limite 12 gardée ; marque `update-restart` retirée ; l'application relancée se dit à jour |
| « Quitter » dans la zone de notification, mise à jour prête | Installation sans relance | Registre et exécutable en 0.1.1 en 2 s ; application non relancée ; réglages enregistrés |
| Copie portable, manifeste 0.1.2 | Bandeau « Version 0.1.2 disponible », rien de téléchargé | Conforme : seule `latest.json` est demandée |

Correction apportée par le test : le plugin laisse chaque installeur téléchargé dans `%TEMP%` (2,8 Mo par mise à jour). Ces fichiers sont maintenant retirés juste avant la première vérification du lancement suivant. Un test unitaire couvre ce nettoyage.

Les deux builds de test n'ont changé que la version de `tauri.conf.json` : la barre de titre et À propos, qui lisent la version de Cargo, affichaient encore 0.1.0 après la mise à jour. Une vraie release change les deux versions, et la CI vérifie qu'elles concordent.

Restent à faire : la lecture de `latest.json` sur GitHub (possible quand le dépôt sera public, à la v1.0.0), Windows 10 22H2, et l'installation à la fermeture de la fenêtre quand la réduction dans la zone de notification est coupée.

## Version candidate 1.0.0-rc.1 (WCL-043)

Bilan du 13 décembre 2026 : critères d'acceptation V1 du [PRD](../product/PRD.md#critères-dacceptation-v1), puis vérifications d'avant release. Chaque ligne renvoie à sa mesure ; une case sans mesure reste ouverte.

| Critère du PRD | Preuve | État |
| --- | --- | --- |
| Aucun appui transmis au-delà de la limite sur une seconde glissante | Propriété vérifiée par proptest sur le moteur (#57) ; banc du prototype ; en jeu, pic transmis 5 à la limite 5 (T1) et 10 à la limite 10 (T6) | Atteint |
| Aucun bouton resté enfoncé (combat, objet, inventaire, changement de mode en combat) | Propriété « tout relâchement est transmis » (#57) ; T6 en combat, gauche et droit, 808 appuis, tous les relâchements transmis | Partiel : inventaire et changement de mode en combat non rejoués en jeu |
| Temps dans le hook sous 1 ms au 99e centile | T1 et T7 : p99 2 µs, max 35 µs, aucun au-delà de 1 ms | Atteint |
| Processeur sous 1 % et mémoire sous 40 Mo, fenêtre fermée | WCL-034 : 0,27 % d'un cœur ; T7 : 0,50 %, 5,2 Mo de mémoire de travail | Atteint |
| Blocage confirmé sur 1.8.9 et sur une version récente (T1, T2) | 1.8.9 : T1 réussi (Lunar). Version récente : T2 échoué sur 26.2 (R2) ; décision Q3 du 12 décembre 2026 : la V1 vise 1.8.9 et 1.7.10, les versions récentes sont signalées, jamais filtrées | Atteint pour 1.8.9 ; critère « version récente » remplacé par la décision Q3 |
| La souris retrouve un fonctionnement normal après arrêt | Tests du cycle de vie (#68) : arrêt, reprise, crash simulé ; désinstallation vérifiée par l'installeur | Partiel : pas de mesure en jeu après « Quitter » |
| Binaires signés, sommes SHA-256 publiées, documentation à jour | Sommes : `SHA256SUMS.txt` publié avec la rc ; quatre fichiers revérifiés après téléchargement. Signature Authenticode : absente ; abandonnée le 13 décembre 2026 après le refus de SignPath Foundation (Q7). Documentation : WCL-041 et WCL-042 | Sommes et documentation atteintes ; signature abandonnée (Q7) |

| Avant chaque release | Résultat |
| --- | --- |
| CI verte sur la branche `release/*` | Verte sur le commit tagué `3793fd8` (PR #80 vers `main`, non fusionnée : une préversion part de sa branche). Deux corrections avant : le test du bandeau des clics injectés, instable sous charge, et le banc du prototype, bloqué par le `clippy.toml` racine |
| T1, T3, T6 et T7 rejoués sur le build signé | À faire en jeu sur la rc installée (build non signé) |
| Installation, mise à jour et désinstallation sur une machine propre | Installeur téléchargé, installé en silencieux sur le PC de développement : registre en 1.0.0-rc.1, éditeur Wildya Network, raccourci du menu Démarrer, À propos `1.0.0-rc.1+3793fd8`, moteur en veille. Désinstallé : dossier, registre et raccourci retirés, réglages gardés. Archive portable : même version, même build. La mise à jour est vérifiée sur des builds locaux ([WCL-040](#mise-à-jour-signée-wcl-040)) ; depuis la rc, elle attend une version suivante et le dépôt public. Reste : une machine propre |
| Signature et sommes SHA-256 vérifiées sur les fichiers téléchargés | Sommes : `OK` pour les quatre fichiers, par `checksums.mjs` et par la commande PowerShell du guide. Signature de mise à jour valide, clé `944D02CAA5D318E8`, version signée 1.0.0-rc.1. `latest.json` : version, deux plateformes, adresse de l'installeur de ce tag, signature identique au `.sig`. Authenticode : `NotSigned`, attendu (Q7) |

La rc est un brouillon de release, publié par le mainteneur. Restent pour WCL-043 : T1, T3, T6 et T7 rejoués en jeu sur la rc installée, l'inventaire et le changement de mode en combat, la souris en jeu après « Quitter », et une machine propre. Pas de signature Authenticode (Q7).

## Compatibilité

Matrice complète dans l'ADR : 1.8.9 vanilla et clients tiers, 1.7.10, Minecraft en administrateur, sur Windows 10 22H2 et Windows 11. Les versions 1.13 et plus sont hors V1. Une case ne passe à « compatible » qu'après T1 ou T2 sur cette combinaison. Linux et macOS : [liste à vérifier](#linux-et-macos--à-vérifier-à-la-main).

## Avant chaque release

- CI verte sur la branche `release/*`.
- T1, T3, T6 et T7 rejoués sur le build signé.
- Installation, mise à jour et désinstallation vérifiées sur une machine propre de chaque système.
- Signature et sommes SHA-256 vérifiées sur les fichiers téléchargés depuis la release.

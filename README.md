<p align="center"><img src="docs/images/logo.svg" width="88" alt="Logo Wildya CPS Limiter"></p>

<h1 align="center">Wildya CPS Limiter</h1>

<p align="center">Garde tes clics sous la limite du serveur Wildya Network.<br>Aucun clic retardé, rejoué ni ajouté.</p>

> **Statut : version candidate.** La v1.0.0-rc.1, une préversion Windows, est publiée et testée en jeu (1.8.9, Windows 11). Depuis : nouvelle interface, nouveau Smart CPS, versions Linux et macOS. Elles passent les tests automatiques, mais n'ont pas encore été essayées en jeu ([ROADMAP](ROADMAP.md)).

<p align="center"><img src="docs/images/limitation.png" width="380" alt="Fenêtre du limiteur : 18 CPS transmis, 22 cliqués, 4 retirés"></p>

## Présentation

Le serveur Wildya Network sanctionne au-delà de 20 clics par seconde (CPS). Un joueur qui clique en butterfly (deux doigts sur le même bouton) dépasse cette limite sans le vouloir, par rafales de quelques centaines de millisecondes.

Wildya CPS Limiter est une application pour Windows, Linux et macOS qui observe les appuis du bouton de la souris et supprime ceux qui dépassent la limite choisie. Sous la limite, elle ne touche à rien. Un appui est transmis tout de suite ou supprimé : il n'est jamais retardé, jamais mis en file d'attente, et l'application ne fabrique jamais de clic.

Elle ne touche pas au jeu : ni injection dans Minecraft, ni lecture de sa mémoire, ni driver noyau. Elle ne promet pas d'être indétectable et ne contourne aucun anticheat.

## Fonctionnalités

Deux modes, l'un **ou** l'autre :

- **Smart CPS** : une limite de 10 à 20 CPS, 18 par défaut. Aucun clic n'est retiré tant que tu ne dépasses pas ta limite. Au-dessus, l'outil retire les clics en trop sans arrêter ton épée.
- **Debounce** : un écart minimal de 0 à 20 ms entre deux clics, à régler toi-même. À 0 ms, rien n'est retiré.

Et autour :

- **Un seul écran** : tes CPS, un graphe compact des clics transmis et retirés, ton réglage. Clique dans le graphe pour essayer sans lancer le jeu.
- **Minecraft seulement** : la souris n'est filtrée que quand le jeu est au premier plan. Ou partout, au choix.
- **Zone de notification** : le limiteur continue fenêtre fermée.
- **Mises à jour signées** : vérifiées, puis installées quand tu quittes, jamais pendant une partie.
- **Rien ne sort du PC** : pas de télémétrie. Seule requête réseau : la lecture de la dernière version publiée, désactivable.

Le fonctionnement détaillé est dans [CPS_ALGORITHM.md](docs/architecture/CPS_ALGORITHM.md).

## Captures

Captures de l'application avec des clics simulés.

| Debounce | Paramètres | Thème clair |
| --- | --- | --- |
| ![Mode Debounce](docs/images/debounce.png) | ![Paramètres](docs/images/parametres.png) | ![Thème clair](docs/images/clair.png) |

Tous les écrans et leurs états : [SCREENS.md](docs/design/SCREENS.md).

## Installation

| Système | Fichiers | Autorisation |
| --- | --- | --- |
| Windows 10 et 11, x64 | Installeur, ou archive portable | Aucune |
| Linux, x64 | AppImage, ou `.deb` pour Debian et Ubuntu | Mot de passe, une fois |
| macOS 11 et plus, Intel et Apple Silicon | `.dmg` | Accessibilité, dans Réglages Système |

Les versions Linux et macOS arrivent avec la prochaine préversion. Chaque version est accompagnée d'un fichier `SHA256SUMS.txt` pour vérifier le téléchargement. Windows et macOS avertissent au premier lancement que l'éditeur est inconnu ([Signature](#signature)). Guide du joueur : [INSTALLATION.md](docs/user/INSTALLATION.md). Détails : [RELEASE.md](docs/deployment/RELEASE.md).

Les releases de ce dépôt public sont le seul canal de téléchargement.

## Signature

Chaque version est construite par GitHub Actions à partir de ce dépôt, jamais sur un PC. Elle n'a pas de signature Authenticode : un certificat se paie chaque année, et SignPath Foundation, qui signe gratuitement des projets open source, a jugé celui-ci trop récent le 13 décembre 2026. Au premier lancement, Windows SmartScreen peut donc afficher « Windows a protégé votre ordinateur ». Sous macOS, l'application n'est pas notariée par Apple : il faut l'autoriser une fois dans Réglages Système. Ce qui protège le joueur : la somme SHA-256 de chaque fichier, dans `SHA256SUMS.txt`, à vérifier avant de lancer ([INSTALLATION.md](docs/user/INSTALLATION.md)), et la signature des mises à jour, que le limiteur vérifie avec sa clé publique avant d'installer.

## Configuration

| Réglage | Valeurs | Par défaut |
| --- | --- | --- |
| Mode | Smart CPS, Debounce | Smart CPS |
| Limite (Smart CPS) | 10 à 20 CPS | 18 |
| Écart minimal (Debounce) | 0 à 20 ms | 10 ms |
| Filtrer | Minecraft, Partout | Minecraft |
| Boutons | Clic gauche, clic droit | Clic gauche seul |
| Lancer au démarrage de l'ordinateur | Oui, non | Non |
| Démarrer sans ouvrir la fenêtre | Oui, non | Non |
| Rester actif quand je ferme la fenêtre | Oui, non | Oui |
| Chercher les mises à jour | Oui, non | Oui |
| Thème | Sombre, clair, système | Sombre |

Tout réglage s'applique immédiatement, même en pleine partie, et se retrouve au lancement suivant. Fichiers : `%APPDATA%\Wildya\CPS Limiter` sous Windows, `~/.config/wildya-cps-limiter` sous Linux, `~/Library/Application Support/Wildya CPS Limiter` sous macOS.

## Technologies

| Couche | Choix | Pourquoi |
| --- | --- | --- |
| Interception | Windows : hook `WH_MOUSE_LL`. Linux : evdev et uinput. macOS : `CGEventTap` | Voit chaque appui avant le jeu et peut le supprimer, sans driver. |
| Moteur | Rust | Le même sur les trois systèmes ; pas de ramasse-miettes, mémoire sûre. |
| Application | Tauri 2 | Exécutable léger, zone de notification, commandes et événements typés. |
| Interface | React, TypeScript, Vite, Tailwind CSS, Lucide | Interface web légère qui reprend la charte du site Wildya. |

Le graphe est en HTML et CSS, sans bibliothèque. Les choix et les options écartées sont justifiés dans l'[ADR-001](docs/adr/ADR-001.md).

## Compatibilité

La V1 vise la 1.8.9 et la 1.7.10. Une case ne passe à « compatible » qu'après un test en jeu ; « présumé compatible » : même bibliothèque (LWJGL 2) qu'une version testée, sans test propre. Résultats : [prototype](docs/development/PROTOTYPE.md) et [tests en jeu du build final](docs/development/TESTING.md#tests-en-jeu-du-build-final-wcl-035).

| Version · client | Windows 10 22H2 | Windows 11 24H2+ |
| --- | --- | --- |
| 1.8.9 vanilla (LWJGL 2) | présumé compatible | présumé compatible |
| 1.8.9 Lunar Client | à tester | compatible |
| 1.8.9 autres clients | à tester | à tester |
| 1.7.10 vanilla (LWJGL 2) | présumé compatible | présumé compatible |
| Minecraft lancé en administrateur | à tester | compatible, limiteur relancé en administrateur |
| 1.13 et plus | non pris en charge | non pris en charge |

| Système | État |
| --- | --- |
| Linux, X11 ou Wayland avec XWayland | Filtrage vérifié par les tests sur des souris virtuelles du noyau, à tester en jeu |
| macOS 11 et plus | Compile et passe les tests automatiques, filtrage à tester |

Sous Windows, sur les versions récentes (mesuré sur 26.2), le jeu lit les clics par une voie que l'outil ne peut pas filtrer sans driver. L'app le signale au lieu de faire semblant de limiter.

## Releases

Chaque version est publiée dans l'onglet [Releases](https://github.com/Hitow0/wildya-cps-limiter/releases) du dépôt, avec les fichiers de chaque système, `SHA256SUMS.txt` et les notes de version. Historique : [CHANGELOG.md](CHANGELOG.md).

## FAQ

**Est-ce de la triche ?**
Non. L'outil ne fait que supprimer des appuis : jamais il n'en donne plus que tu n'en fais. Il n'ajoute aucun clic, ne lit pas le jeu et ne cache pas son fonctionnement.

**Mes clics sont-ils retardés ?**
Non. Un appui est transmis à l'instant où tu cliques, ou supprimé. Aucune file d'attente.

**Mon épée peut-elle s'arrêter à cause de l'outil ?**
Pas en Smart CPS avec une limite de 10 à 18 : un clic passe toujours si le dernier date de 200 ms ou plus, avant la fin de l'animation du coup. Tes CPS peuvent alors dépasser ta limite de 1 à 3, jamais 20. À 19 ou 20, il reste trop peu de marge pour le garantir à très haute cadence.

**Pourquoi 18 et pas 20 par défaut ?**
Le serveur compte les paquets qu'il reçoit ; la latence réseau peut rapprocher deux clics. Deux CPS de marge couvrent ce cas, et laissent de la place pour garder l'épée en mouvement.

**Smart CPS ou Debounce ?**
Smart CPS si tu dépasses 20 CPS : c'est lui qui te protège. Debounce si ta souris double-clique ou si tu préfères régler ton écart. Le debounce ne plafonne pas tes CPS, et trop haut il coupe de vrais clics : sur un butterfly enregistré à 18 CPS, 3,5 % à 10 ms et 20 % à 20 ms.

**Mon antivirus se plaint.**
Une écoute globale de la souris peut ressembler à un logiciel espion pour certaines heuristiques. Vérifie la somme SHA-256 avant de lancer : [INSTALLATION.md](docs/user/INSTALLATION.md). Voir aussi [SECURITY.md](docs/security/SECURITY.md).

**Pourquoi Linux et macOS demandent-ils une autorisation ?**
Ces systèmes interdisent par défaut à un logiciel de retirer un clic. Tu l'accordes une fois ; ce qu'elle permet exactement est dans [SECURITY.md](docs/security/SECURITY.md#linux).

## Documentation

| Sujet | Document |
| --- | --- |
| Décisions techniques | [docs/adr/ADR-001.md](docs/adr/ADR-001.md) |
| Produit | [docs/product/PRD.md](docs/product/PRD.md) |
| Design system | [docs/design/DESIGN_SYSTEM.md](docs/design/DESIGN_SYSTEM.md) |
| Écrans | [docs/design/SCREENS.md](docs/design/SCREENS.md) |
| Architecture | [docs/architecture/OVERVIEW.md](docs/architecture/OVERVIEW.md) |
| Moteur d'entrée | [docs/architecture/INPUT_ENGINE.md](docs/architecture/INPUT_ENGINE.md) |
| Algorithme CPS | [docs/architecture/CPS_ALGORITHM.md](docs/architecture/CPS_ALGORITHM.md) |
| Sécurité et confidentialité | [docs/security/SECURITY.md](docs/security/SECURITY.md) |
| Développement | [docs/development/CONTRIBUTING.md](docs/development/CONTRIBUTING.md) |
| Tests | [docs/development/TESTING.md](docs/development/TESTING.md) |
| Prototype technique, résultats | [docs/development/PROTOTYPE.md](docs/development/PROTOTYPE.md) |
| Livraison | [docs/deployment/RELEASE.md](docs/deployment/RELEASE.md) |
| Installation et vérification | [docs/user/INSTALLATION.md](docs/user/INSTALLATION.md) |
| Dépannage | [docs/troubleshooting/TROUBLESHOOTING.md](docs/troubleshooting/TROUBLESHOOTING.md) |
| Règles Git et tickets | [CONTRIBUTING.md](CONTRIBUTING.md) |
| Feuille de route | [ROADMAP.md](ROADMAP.md) |

## Crédits

- Conçu pour Wildya Network.
- Charte graphique reprise de la refonte du site Wildya.
- Polices : Unbounded, Inter, JetBrains Mono (SIL Open Font License). Icônes : Lucide (licence ISC).

## Licence

Copyright © 2026 Wildya Network. Logiciel libre sous [licence publique générale GNU, version 3](LICENSE) (GPL-3.0-only) : tu peux l'utiliser, l'étudier, le modifier et le redistribuer, à condition qu'une version redistribuée reste sous la même licence, avec son code source.

Termes additionnels de l'article 7 de la licence : elle ne donne aucun droit d'utiliser les noms « Wildya » et « Wildya Network » ni leurs logos (7 e), et une version modifiée doit porter un autre nom, pour ne pas passer pour l'originale (7 c).

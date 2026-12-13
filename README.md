<p align="center"><img src="docs/images/logo.svg" width="88" alt="Logo Wildya CPS Limiter"></p>

<h1 align="center">Wildya CPS Limiter</h1>

<p align="center">Garde tes clics sous la limite du serveur Wildya Network.<br>Aucun clic retardé, rejoué ni ajouté.</p>

> **Statut : en conception.** La maquette et l'[ADR-001](docs/adr/ADR-001.md) ont été validées le 12 décembre 2026. Le moteur n'est pas encore écrit et aucune version n'est publiée. Prochaine étape : le prototype technique ([ROADMAP](ROADMAP.md)).

![Tableau de bord pendant une limitation](docs/images/dashboard.png)

## Présentation

Le serveur Wildya Network sanctionne au-delà de 20 clics par seconde (CPS). Un joueur qui clique en butterfly (deux doigts sur le même bouton) dépasse cette limite sans le vouloir, par rafales de quelques centaines de millisecondes.

Wildya CPS Limiter est une application Windows qui observe les appuis du bouton de la souris et supprime ceux qui dépasseraient la limite choisie. Un appui est transmis tout de suite ou supprimé : il n'est jamais retardé, jamais mis en file d'attente, et l'application ne fabrique jamais de clic.

Elle ne touche pas au jeu : ni injection dans Minecraft, ni lecture de sa mémoire, ni driver noyau. Elle ne promet pas d'être indétectable et ne contourne aucun anticheat.

## Fonctionnalités prévues (V1)

- **Smart CPS Limiter** : limite réglable de 1 à 20 CPS, 18 par défaut, calculée sur une seconde glissante.
- **Lissage** pensé pour les 20 ticks par seconde du jeu : Désactivé, Standard ou Fort.
- **Debounce** réglable de 0 à 10 ms, comme le réglage des souris, contre les rebonds du switch.
- **No Debounce** : aucun filtrage, statistiques toujours visibles, avertissement clair.
- **Périmètre** : Minecraft uniquement (détection du premier plan, sans injection) ou global.
- **Visualisation** : CPS en direct (détectés, transmis, bloqués), timeline des clics, histogramme sur 30 s, journal avec la raison de chaque blocage, fluidité et régularité.
- **Zone de notification** : le limiteur continue fenêtre fermée ; menu pour changer de mode ou le couper.
- **Rien ne sort du PC** : pas de télémétrie, réglages locaux, statistiques en mémoire.

Le fonctionnement détaillé est dans [CPS_ALGORITHM.md](docs/architecture/CPS_ALGORITHM.md).

## Captures

Captures de la maquette validée. L'application réelle suivra cette maquette.

| Clics | Limiteur |
| --- | --- |
| ![Visualisation des clics](docs/images/clics.png) | ![Configuration du limiteur](docs/images/limiteur.png) |

| Zone de notification | Thème clair |
| --- | --- |
| ![Menu de la zone de notification](docs/images/zone-de-notification.png) | ![Tableau de bord en thème clair](docs/images/dashboard-clair.png) |

Tous les écrans et leurs états : [SCREENS.md](docs/design/SCREENS.md).

## Installation

Aucune version n'est encore disponible. La V1 sera livrée en deux formats, pour Windows 10 et 11 x64 :

- un installeur par utilisateur, sans droits administrateur ;
- une archive portable.

Chaque version est accompagnée d'un fichier `SHA256SUMS.txt` pour vérifier le téléchargement. La version stable sera signée (Authenticode) ; une préversion peut ne pas l'être. Guide du joueur : [INSTALLATION.md](docs/user/INSTALLATION.md). Détails : [RELEASE.md](docs/deployment/RELEASE.md).

> Le dépôt est privé jusqu'à la v1.0.0, puis public : ses releases seront alors le canal de téléchargement (question Q8 de l'ADR).

## Configuration

| Réglage | Valeurs | Par défaut |
| --- | --- | --- |
| Mode | Smart CPS Limiter, No Debounce | Smart CPS Limiter |
| Limite CPS | 1 à 20 | 18 |
| Lissage | Désactivé, Standard, Fort | Standard (Q1 ouverte) |
| Debounce | 0 à 10 ms | 0 ms |
| Périmètre | Minecraft uniquement, Global | Minecraft uniquement |
| Boutons limités | Clic gauche, clic droit | Clic gauche seul |
| Lancement | Au démarrage de Windows, minimisé | Au démarrage, fenêtre ouverte |
| Thème | Sombre, clair, système | Sombre |

Tout réglage s'applique immédiatement, même en pleine partie. Les réglages sont enregistrés dans `%APPDATA%\Wildya\CPS Limiter`.

## Technologies

| Couche | Choix | Pourquoi |
| --- | --- | --- |
| Interception | Hook `WH_MOUSE_LL` (Win32) | Voit chaque appui avant le jeu et peut le supprimer, en mode utilisateur. |
| Moteur | Rust | Pas de ramasse-miettes dans le hook, mémoire sûre. |
| Application | Tauri 2 | Exécutable léger, zone de notification, commandes et événements typés. |
| Interface | React, TypeScript, Vite, Tailwind CSS, Lucide | Interface web légère qui reprend la charte du site Wildya. |
| Graphiques | Canvas 2D (timeline), Recharts (histogramme) | 30 images par seconde sans surcharger React. |

Les choix et les options écartées sont justifiés dans l'[ADR-001](docs/adr/ADR-001.md).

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

Sur les versions récentes (mesuré sur 26.2), le jeu lit les clics par une voie que l'outil ne peut pas filtrer sans driver. L'app le signale au lieu de faire semblant de limiter.

## Releases

Les versions publiées apparaîtront dans l'onglet [Releases](https://github.com/Hitow0/wildya-cps-limiter/releases) du dépôt, avec l'installeur, l'archive portable, `SHA256SUMS.txt` et les notes de version. Historique : [CHANGELOG.md](CHANGELOG.md).

## FAQ

**Est-ce de la triche ?**
Non. L'outil ne fait que supprimer des appuis : tu cliques au maximum à ta limite, jamais plus. Il n'ajoute aucun clic, ne lit pas le jeu et ne cache pas son fonctionnement.

**Mes clics sont-ils retardés ?**
Non. Un appui est transmis à l'instant où tu cliques, ou supprimé. Aucune file d'attente.

**Pourquoi 18 et pas 20 par défaut ?**
Le serveur compte les paquets qu'il reçoit ; la latence réseau peut rapprocher deux clics. Deux CPS de marge couvrent ce cas. Tu peux monter jusqu'à 20.

**À quoi sert le lissage ?**
Le jeu traite les clics 20 fois par seconde (un tick toutes les 50 ms). Deux clics dans le même tick comptent pour le serveur, mais un seul sert en jeu. Le lissage répartit tes clics transmis sur plus de ticks et évite les longs trous en fin de seconde.

**Et le debounce ?**
Si ta souris est réglée à 0 ms de debounce, un seul appui peut parfois compter double (rebond du switch). Le réglage ignore un appui trop proche du précédent. Trop haut, il coupe aussi des appuis butterfly : commence bas.

**Mon antivirus se plaint.**
Un hook souris global peut ressembler à un logiciel espion pour certaines heuristiques. Les binaires officiels sont signés ; vérifie la signature et la somme SHA-256 avant de lancer. Voir [SECURITY.md](docs/security/SECURITY.md).

**macOS ou Linux ?**
Pas en V1.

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

Tous droits réservés, Wildya Network. Voir [LICENSE](LICENSE). La licence définitive est une question ouverte (Q5 de l'ADR).

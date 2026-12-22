# Sécurité et confidentialité

> **Cible V1.** Ce document fixe les engagements de sécurité du produit. Chaque point a été vérifié par l'audit WCL-036 le 12 décembre 2026 ([résultats](#audit-wcl-036)), à refaire avant la release candidate.

Un hook souris global est, techniquement, ce qu'utilise un logiciel espion. L'application doit donc être irréprochable sur ce qu'elle fait, ce qu'elle garde et ce qu'elle signe, et le dire clairement.

## Engagements

| Engagement | Comment il est tenu |
| --- | --- |
| Aucun driver noyau | Interfaces du système en mode utilisateur uniquement (D1, D12). |
| Aucune injection dans le jeu | Détection du premier plan par la classe de fenêtre ; aucune DLL chargée dans Minecraft, aucune lecture de sa mémoire ou de ses fichiers. Les processus sont ouverts avec `PROCESS_QUERY_LIMITED_INFORMATION` seulement. |
| Aucun clic ajouté | Le moteur ne peut que transmettre ou supprimer un événement réel. Sous Linux, transmettre veut dire réémettre l'événement reçu, tel quel et aussitôt, par une copie de la souris ([Linux](#linux)). Sous Windows, le code livré n'appelle jamais `SendInput`, `keybd_event` ni `mouse_event` : `clippy.toml` les interdit (`disallowed-methods`), seuls deux tests d'intégration et le banc du prototype (`wcl-bench`, clics sur sa propre fenêtre, jamais livré) les utilisent, avec un `allow` justifié. `tao`, la couche fenêtres de Tauri, contient un contournement qui simule Alt par `SendInput` quand Windows refuse le premier plan ; il n'est atteint que par `set_focus`, que l'application n'appelle jamais (interdit aussi par `clippy.toml`) et que l'interface n'a pas la permission d'appeler. |
| Clavier jamais observé | Aucun hook clavier, aucun Raw Input clavier ; sous Linux, un clavier n'est jamais ouvert ni pris ; sous macOS, le tap ne demande que les boutons de la souris. Les seules lectures de l'état du clavier (`GetKeyboardState`, `GetAsyncKeyState`) sont celles de `tao`, pour les touches reçues par la fenêtre de l'application elle-même. |
| Aucune dissimulation | Fenêtre et icône visibles, nom de processus explicite, aucun masquage aux outils système ou aux anticheats. |
| Réseau minimal | Une seule requête, désactivable : la vérification des mises à jour sur GitHub (WCL-040). Rien n'est envoyé ([Événements et données](#événements-et-données)). |
| Aucun service persistant | Pas de service Windows, pas de tâche planifiée. Le démarrage automatique est une option : clé `Run`, fichier `.desktop` ou `LaunchAgent` de l'utilisateur. |
| Droits minimaux | Installation par utilisateur, sans administrateur. L'élévation n'est demandée que sur action explicite du joueur (Minecraft lancé en administrateur). Sous Linux, l'application ne tourne jamais en root : seule l'installation de la règle udev demande le mot de passe. |

## Permissions

### Windows

| API | Usage | Données lues |
| --- | --- | --- |
| `SetWindowsHookExW(WH_MOUSE_LL)` | Décider pour chaque appui | Type d'événement, drapeaux d'injection. Les coordonnées du curseur sont ignorées. |
| `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)`, `GetForegroundWindow` | Savoir si Minecraft est au premier plan | Identifiant de fenêtre |
| `GetWindowThreadProcessId`, `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`, `QueryFullProcessImageNameW`, `GetClassNameW` | Reconnaître Minecraft | Nom de l'exécutable et classe de la fenêtre au premier plan, jamais d'autres processus. |
| `GetExitCodeProcess` | Garder l'alerte « Minecraft tourne en administrateur » tant que ce jeu tourne | Fin ou non du processus du jeu, rien d'autre |
| `GetWindowTextW` | Afficher la version du jeu | Titre de la fenêtre au premier plan, lu seulement si c'est une fenêtre de jeu ; jamais gardé pour une autre fenêtre. |
| `OpenProcessToken`, `GetTokenInformation(TokenElevation)` | Jeu lancé en administrateur (UIPI), application élevée | Élévation du jeu au premier plan et de l'application |
| `RegisterRawInputDevices` (souris : page 1, usage 2, `RIDEV_INPUTSINK`), `GetRawInputData` | Chien de garde du hook | Présence d'appuis, en lecture seule |
| `PowerRegisterSuspendResumeNotification` | Remettre le moteur à zéro à la sortie de veille | Événement de reprise |
| `RegCreateKeyExW`, `RegSetValueExW`, `RegDeleteValueW`, `RegQueryValueExW` | Démarrage avec Windows ; mise à jour | Une valeur de `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, celle de l'application ; dossier d'installation de l'application (`InstallLocation` de sa propre entrée de désinstallation), pour savoir si l'exécutable courant est celui qu'une mise à jour peut remplacer |
| `WinVerifyTrust`, `CertGetNameStringW` | Paramètres : signature de l'exécutable | Signature de l'exécutable de l'application, vérifiée hors ligne |
| `ShellExecuteW` (« open »), `ShellExecuteExW` (« runas ») | Site officiel et pages des versions ; relance en administrateur, avec l'accord UAC du joueur ; installeur d'une mise à jour vérifiée (plugin updater) | Adresses fixées dans le binaire ; chemin de l'exécutable de l'application ; installeur téléchargé dans `%TEMP%`, signature vérifiée |
| `SetForegroundWindow` | Mettre la fenêtre de l'application au premier plan quand le joueur l'ouvre | Aucune. Un refus de Windows est accepté, sans contournement. |

### Linux

| Accès | Usage | Données lues |
| --- | --- | --- |
| `/dev/input/event*`, `EVIOCGRAB` | Lire les souris physiques et les prendre pendant le jeu | Événements des souris : boutons, mouvements, molette. Les boutons gauche et droit servent à la décision ; le reste est recopié sans être gardé. Chaque périphérique lisible est ouvert le temps de vérifier que c'est une souris ; un clavier est refermé aussitôt. |
| `/dev/uinput` | Créer la copie filtrée de chaque souris | — |
| Serveur X11 | Fenêtre active : processus, classe, titre | Lus pour reconnaître Minecraft et sa version, jamais gardés pour une autre fenêtre |
| `/proc/<pid>/cmdline`, `/proc/<pid>/exe` | Reconnaître Minecraft | Ligne de commande du processus au premier plan. Celle de Minecraft contient le jeton de session du joueur : elle est comparée à quelques mots en mémoire, jamais gardée, affichée ni écrite. |
| `pkexec` | Installer la règle udev, quand le joueur clique « Autoriser » | — |

La [règle udev](../../crates/mouse-input/linux/70-wildya-cps-limiter.rules) utilise `uaccess` : l'utilisateur assis devant l'ordinateur peut lire ses souris et créer un périphérique d'entrée. **Cette permission vaut pour tous ses programmes**, pas seulement pour le limiteur : un programme malveillant déjà lancé sous son compte pourrait lire ses clics ou simuler des entrées. C'est le prix du filtrage sous Linux, et la même permission que demandent d'autres outils de souris et de manette. Les claviers restent interdits en lecture. Pour la retirer : désinstaller le paquet, ou supprimer `/etc/udev/rules.d/70-wildya-cps-limiter.rules`.

### macOS

| Accès | Usage | Données lues |
| --- | --- | --- |
| `CGEventTap` (autorisation Accessibilité) | Décider pour chaque appui | Bouton, processus source du clic. Le clavier n'est pas demandé, la position du curseur est ignorée. |
| `NSWorkspace` | Application au premier plan | Identifiant du processus |
| `sysctl(KERN_PROCARGS2)` | Reconnaître Minecraft | Ligne de commande du processus au premier plan, avec les mêmes règles que sous Linux |

L'autorisation Accessibilité est large : macOS n'en propose pas de plus étroite pour supprimer un clic. L'application n'en fait rien d'autre. Elle n'est ni notariée ni signée par un compte développeur Apple : macOS avertit au premier lancement.

### Tauri

Capacités au strict minimum : aucune permission de système de fichiers générique, aucun accès shell, aucune requête HTTP depuis l'interface. Les seules commandes exposées sont celles du contrat frontend/backend ([OVERVIEW.md](../architecture/OVERVIEW.md#communication-frontend-et-backend)). Politique de sécurité du contenu stricte : aucun script distant, polices et images embarquées.

Capacités accordées à la fenêtre principale (`apps/desktop/src-tauri/capabilities/main.json`). Toute permission ajoutée doit apparaître ici, avec sa raison.

| Permission | Raison | Depuis |
| --- | --- | --- |
| `core:window:allow-start-dragging` | Déplacer la fenêtre par la barre de titre personnalisée (fenêtre sans décoration). | WCL-009 |
| `core:window:allow-minimize` | Bouton « Réduire » de la barre de titre. | WCL-009 |
| `core:window:allow-close` | Bouton « Fermer » : la fenêtre est détruite, l'application reste dans la zone de notification. | WCL-009 |
| `allow-get-state`, `allow-set-config`, `allow-set-enabled`, `allow-subscribe-snapshots` | Commandes du contrat ([OVERVIEW.md](../architecture/OVERVIEW.md#communication-frontend-et-backend)). Chaque valeur reçue est validée côté Rust. | WCL-012 |
| `allow-request-permission` | Demander l'autorisation de filtrer la souris sous Linux et macOS. Ne prend aucun argument : la règle installée est dans le binaire. | 1.0.0 |
| `allow-relaunch-elevated` | Relancer l'application en administrateur quand Minecraft tourne élevé. Windows demande l'accord du joueur (UAC) à chaque fois. | WCL-012 |
| `allow-trial-press` | Zone d'essai du graphe : un moteur à part décide les appuis faits dans la fenêtre. | WCL-027 |
| `allow-set-preferences` | Préférences, dont le lancement au démarrage (compte de l'utilisateur, sans droits administrateur). | WCL-028 |
| `allow-get-about`, `allow-open-website` | Bas des paramètres : signature vérifiée par Windows, hors ligne ; ouverture du seul site officiel, adresse fixée dans le binaire. | WCL-028 |
| `allow-check-update`, `allow-install-update`, `allow-open-release-notes` | Mises à jour : vérifier maintenant, installer celle que le Rust a téléchargée et vérifiée, ouvrir la page d'une version du dépôt. L'interface ne fournit ni adresse ni fichier. | WCL-040 |

Aucune autre permission : `build.rs` déclare les treize commandes de l'application, toute autre commande est refusée par Tauri (vérifié : `plugin:fs|read_file` répond « not allowed by ACL »). Pas de `core:default`, pas de plugin de fichiers, de shell, de HTTP ni de presse-papiers. Le plugin de notifications (WCL-029) n'est appelé que depuis le Rust : aucune de ses permissions n'est accordée à l'interface (vérifié : `plugin:notification|notify` répond « not allowed »). Le plugin de mise à jour (WCL-040) non plus : l'interface passe par les trois commandes ci-dessus. L'interface est servie par le protocole interne de Tauri, l'API globale `window.__TAURI__` est désactivée et les prototypes JavaScript sont gelés (`freezePrototype`).

Politique de sécurité du contenu (`tauri.conf.json`) :

| Directive | Valeur | Raison |
| --- | --- | --- |
| `default-src`, `script-src`, `font-src` | `'self'` | Scripts et polices du bundle seulement. |
| `style-src` | `'self' 'unsafe-inline'` | Styles en ligne de React (largeurs de barres, couleurs d'état) ; aucun script en ligne. |
| `img-src` | `'self' data:` | Icônes SVG du bundle. |
| `connect-src` | `ipc: http://ipc.localhost` | Canal de commandes avec l'hôte, rien d'autre. |
| `object-src`, `base-uri`, `form-action`, `frame-ancestors` | `'none'` | Ni plugin, ni formulaire, ni intégration dans une autre page. |

## Surface d'attaque

| Entrée | Risque | Mesure |
| --- | --- | --- |
| Fichier de réglages (`config.json`) | Valeurs hors bornes, fichier corrompu | Chaque champ validé au chargement par les mêmes règles que `set_config` ; valeur invalide ou champ inconnu remplacé par la valeur par défaut, les autres gardés ; fichier illisible renommé `config.corrupt.json`, réglages par défaut, et signalé. Écriture par fichier temporaire renommé : jamais de fichier à moitié écrit. |
| Fichier de préférences (`preferences.json`) | Valeurs hors bornes, fichier corrompu | Mêmes règles que le fichier de réglages. La case « Lancer au démarrage de l'ordinateur » suit l'état réel du système, pas le fichier. |
| Lancement au démarrage | Persistance au-delà de ce que le joueur a choisi | Une seule entrée, dans le compte de l'utilisateur (clé `Run`, `~/.config/autostart` ou `~/Library/LaunchAgents`), écrite seulement quand le joueur coche la case et supprimée quand il la décoche ; aucun service, aucune tâche planifiée, aucune clé machine. |
| Commandes de l'interface | Appel avec des valeurs arbitraires | Validation côté Rust de chaque champ, jamais côté interface seulement. `open_website` ne prend aucun argument : l'interface ne peut pas faire ouvrir une autre adresse. `open_release_notes` n'ouvre que la page d'une version du dépôt, d'après la version de l'exécutable ou celle du manifeste, réduite aux chiffres, lettres, points et tirets. |
| Mises à jour (WCL-040) | Fichier remplacé par un tiers ; retour forcé à une ancienne version | Manifeste lu en HTTPS sur GitHub. Avant toute installation, le plugin updater vérifie la signature minisign du fichier (installeur, AppImage ou archive macOS) avec la clé publique embarquée, et que la version signée est la version annoncée (`requireSignedVersion`) ; seule une version plus récente est acceptée. Clé privée dans les secrets de la CI, jamais dans le dépôt. La release vérifie la signature avant de publier (`scripts/verify-update-signature.mjs`). |
| Clics d'un logiciel | Blanchir un autoclicker à travers le limiteur | Laissés tels quels, jamais filtrés (D4). |
| Règle udev installée par `pkexec` | Exécution en root d'un script détourné | Script et règle sont dans le binaire, sans argument venu de l'interface ; `pkexec` affiche la demande et attend le mot de passe. |
| Interface web | Contenu distant | Aucun contenu distant chargé. La fenêtre refuse toute navigation hors de l'interface embarquée (`on_navigation`) : un lien ou un script injecté ne peut pas y ouvrir une autre page. Les capacités Tauri ne valent que pour l'interface embarquée. |
| Instance multiple | Deux filtres concurrents | Instance unique. |

## Événements et données

- **Ce qui est traité** : type d'événement souris, bouton, instant, drapeaux d'injection, processus au premier plan.
- **Ce qui est conservé** : les appuis des dernières secondes, en mémoire uniquement.
- **Ce qui est écrit sur le disque** : dans le dossier des réglages (`%APPDATA%\Wildya\CPS Limiter`, `~/.config/wildya-cps-limiter` ou `~/Library/Application Support/Wildya CPS Limiter`), les réglages (`config.json`), les préférences (`preferences.json`) et un fichier illisible mis de côté (`*.corrupt.json`). L'entrée de lancement au démarrage, si le joueur l'a choisie. Sous Linux, la règle udev, si le joueur l'a autorisée. La marque `update-restart` (vide) laissée par « Redémarrer », effacée au lancement suivant. Une mise à jour téléchargée, retirée au lancement suivant sous Windows. Aucun journal, aucun horodatage de clic.
- **Ce qui sort du PC** : rien. Une seule requête, désactivable (Paramètres, « Chercher les mises à jour ») : la lecture de `latest.json` sur la dernière release du dépôt GitHub, 30 s après le lancement puis toutes les 6 h, et le téléchargement de la mise à jour s'il y a une version plus récente. Rien n'est envoyé, ni version installée ni identifiant : GitHub voit l'adresse IP et l'agent `tauri-plugin-updater/2.14.1`. Pas de télémétrie, pas de rapport de plantage automatique.

## Confidentialité

L'application ne connaît pas le pseudo du joueur, ne lit pas le jeu, n'enregistre pas la position du curseur et ne garde pas l'historique des clics. Un joueur peut supprimer toute trace en désinstallant l'application et en supprimant le dossier des réglages.

## Signature et intégrité

- Pas de signature Authenticode, v1.0.0 comprise. Décision du 13 décembre 2026 (Q7) : SignPath Foundation, qui signe gratuitement des projets open source, a jugé le projet trop récent, et un certificat payant est écarté. Windows SmartScreen avertit donc au premier lancement.
- Versions construites par GitHub Actions depuis le tag, jamais sur un PC. **Aucune clé privée ni aucun certificat dans le dépôt**, ni dans un artefact de build.
- Secrets dans les secrets du dépôt : un workflow lancé par la pull request d'un fork ne les reçoit pas, et seul le mainteneur pousse les tags. Les passer dans un environnement `release` protégé reste possible ([RELEASE.md](../deployment/RELEASE.md#secrets)).
- `SHA256SUMS.txt` publié avec chaque release, revérifié par la CI ; procédure des joueurs dans [INSTALLATION.md](../user/INSTALLATION.md#vérifier-le-téléchargement).
- Mises à jour signées à part, par la clé de mise à jour de Tauri (minisign) : clé publique dans `tauri.conf.json`, clé privée et mot de passe dans les secrets de la CI, créés par le mainteneur ([RELEASE.md](../deployment/RELEASE.md#clé-de-mise-à-jour)). L'application refuse une mise à jour qui ne lui correspond pas.

## Chaîne d'approvisionnement

- Dépendances Rust auditées par `cargo deny` (`deny.toml`) : avis de sécurité RustSec, versions retirées, licences, sources, doublons. Job `rust-deps` du workflow Security, à chaque push et chaque lundi.
- Dépendances npm verrouillées (`npm ci`) et auditées par `npm audit`, développement compris : job `npm-deps`, même cadence.
- Actions GitHub mises à jour par Dependabot ; secrets recherchés par Gitleaks à chaque push.
- Aucune dépendance ajoutée sans justification dans la pull request.

## Vulnérabilités

La procédure de signalement est dans [SECURITY.md](../../SECURITY.md) à la racine.

Une vulnérabilité confirmée donne lieu à un correctif publié en version corrective, à une note dans le CHANGELOG et, si l'impact le justifie, à une annonce aux joueurs.

## Antivirus

Un hook global, un binaire récent et peu diffusé : certaines heuristiques peuvent réagir. Mesures :

- code source public, versions construites par GitHub Actions depuis ce dépôt ;
- pas de compression ni d'obfuscation de l'exécutable ;
- soumission des binaires aux éditeurs d'antivirus en cas de faux positif ;
- documentation publique de ce que fait le hook (ce document).

## Audit WCL-036

Cet audit porte sur la version Windows d'avant le 22 décembre 2026. Les couches Linux et macOS et la refonte de l'interface sont à inclure dans le prochain.

Fait le 12 décembre 2026 sur `develop` et le build release de la branche. À refaire avant la release candidate (WCL-043) : depuis, WCL-040 a ajouté la vérification des mises à jour, seule requête réseau de l'application.

| Point | Méthode | Résultat |
| --- | --- | --- |
| Dépendances Rust | `cargo deny --all-features check` | Avis, retraits, licences et sources : aucun problème. Avertissements seulement : doublons de versions venus de Tauri (`getrandom`, `hashbrown`, `windows-sys`, `zbus`…), sans action possible de notre côté. |
| Dépendances npm | `npm audit` et `npm audit --omit=dev` | 0 vulnérabilité. |
| Code livré | Revue et recherche dans `crates/` et `src-tauri/` | Un seul hook, `WH_MOUSE_LL` ; Raw Input souris seulement ; aucun `SendInput`, `keybd_event` ni `mouse_event` ; processus ouverts en `PROCESS_QUERY_LIMITED_INFORMATION` seulement ; aucune lecture de mémoire, aucune DLL, aucune requête réseau. Inventaire des appels dans [Permissions](#windows). |
| Exécutable release | Table d'imports (`dumpbin /imports`) | Importe `SendInput`, `GetAsyncKeyState` et `GetKeyboardState`, tous trois depuis `tao`. Le premier sert au contournement de `set_focus`, que l'application appelait : **corrigé**, la fenêtre demande maintenant le premier plan par `SetForegroundWindow` seul, et `clippy.toml` interdit `set_focus`. Les deux autres lisent les touches reçues par la fenêtre de l'application. |
| Capacités Tauri et CSP | Relecture de `capabilities/main.json` et `tauri.conf.json` | Conformes aux tableaux ci-dessus. Ajout : navigation limitée à l'interface embarquée. |
| Secrets | Gitleaks sur tout l'historique (workflow Security lancé à la main) | Voir la pull request de WCL-036. |

# Sécurité et confidentialité

> **Cible V1.** Ce document fixe les engagements de sécurité du produit. Chaque point a été vérifié par l'audit WCL-036 le 12 décembre 2026 ([résultats](#audit-wcl-036)), à refaire avant la release candidate.

Un hook souris global est, techniquement, ce qu'utilise un logiciel espion. L'application doit donc être irréprochable sur ce qu'elle fait, ce qu'elle garde et ce qu'elle signe, et le dire clairement.

## Engagements

| Engagement | Comment il est tenu |
| --- | --- |
| Aucun driver noyau | Hook en mode utilisateur uniquement (D1). |
| Aucune injection dans le jeu | Détection du premier plan par la classe de fenêtre ; aucune DLL chargée dans Minecraft, aucune lecture de sa mémoire ou de ses fichiers. Les processus sont ouverts avec `PROCESS_QUERY_LIMITED_INFORMATION` seulement. |
| Aucun événement fabriqué | Le moteur ne peut que transmettre ou supprimer un événement réel. Le code livré n'appelle jamais `SendInput`, `keybd_event` ni `mouse_event` : `clippy.toml` les interdit (`disallowed-methods`), seuls deux tests d'intégration et le banc du prototype (`wcl-bench`, clics sur sa propre fenêtre, jamais livré) les utilisent, avec un `allow` justifié. `tao`, la couche fenêtres de Tauri, contient un contournement qui simule Alt par `SendInput` quand Windows refuse le premier plan ; il n'est atteint que par `set_focus`, que l'application n'appelle jamais (interdit aussi par `clippy.toml`) et que l'interface n'a pas la permission d'appeler. |
| Clavier jamais observé | Aucun hook clavier, aucun Raw Input clavier. Les seules lectures de l'état du clavier (`GetKeyboardState`, `GetAsyncKeyState`) sont celles de `tao`, pour les touches reçues par la fenêtre de l'application elle-même. |
| Aucune dissimulation | Fenêtre et icône visibles, nom de processus explicite, aucun masquage aux outils système ou aux anticheats. |
| Réseau minimal | Une seule requête, désactivable : la vérification des mises à jour sur GitHub (WCL-040). Rien n'est envoyé ([Événements et données](#événements-et-données)). |
| Aucun service persistant | Pas de service Windows, pas de tâche planifiée. Le démarrage automatique passe par la clé `Run` de l'utilisateur, désactivable dans les paramètres. |
| Droits minimaux | Installation par utilisateur, sans administrateur. L'élévation n'est demandée que sur action explicite du joueur (Minecraft lancé en administrateur). |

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
| `WinVerifyTrust`, `CertGetNameStringW` | Onglet À propos : signature de l'exécutable | Signature de l'exécutable de l'application, vérifiée hors ligne |
| `ShellExecuteW` (« open »), `ShellExecuteExW` (« runas ») | Site officiel et pages des versions ; relance en administrateur, avec l'accord UAC du joueur ; installeur d'une mise à jour vérifiée (plugin updater) | Adresses fixées dans le binaire ; chemin de l'exécutable de l'application ; installeur téléchargé dans `%TEMP%`, signature vérifiée |
| `SetForegroundWindow` | Mettre la fenêtre de l'application au premier plan quand le joueur l'ouvre | Aucune. Un refus de Windows est accepté, sans contournement. |

### Tauri

Capacités au strict minimum : aucune permission de système de fichiers générique, aucun accès shell, aucune requête HTTP depuis l'interface. Les seules commandes exposées sont celles du contrat frontend/backend ([OVERVIEW.md](../architecture/OVERVIEW.md#communication-frontend-et-backend)). Politique de sécurité du contenu stricte : aucun script distant, polices et images embarquées.

Capacités accordées à la fenêtre principale (`apps/desktop/src-tauri/capabilities/main.json`). Toute permission ajoutée doit apparaître ici, avec sa raison.

| Permission | Raison | Depuis |
| --- | --- | --- |
| `core:window:allow-start-dragging` | Déplacer la fenêtre par la barre de titre personnalisée (fenêtre sans décoration Windows). | WCL-009 |
| `core:window:allow-minimize` | Bouton « Réduire » de la barre de titre. | WCL-009 |
| `core:window:allow-close` | Bouton « Fermer » : la fenêtre est détruite, l'application reste dans la zone de notification. | WCL-009 |
| `allow-get-state`, `allow-set-config`, `allow-set-enabled`, `allow-reset-stats`, `allow-subscribe-snapshots` | Commandes du contrat ([OVERVIEW.md](../architecture/OVERVIEW.md#communication-frontend-et-backend)). Chaque valeur reçue est validée côté Rust. | WCL-012 |
| `allow-relaunch-elevated` | Relancer l'application en administrateur quand Minecraft tourne élevé. Windows demande l'accord du joueur (UAC) à chaque fois. | WCL-012 |
| `allow-trial-press` | Zone d'essai de la page Limiteur : un moteur à part décide les appuis faits dans la fenêtre, hors session. | WCL-027 |
| `allow-set-preferences` | Préférences, dont le démarrage avec Windows (clé `Run` de l'utilisateur, sans droits administrateur). | WCL-028 |
| `allow-get-about`, `allow-open-website` | Onglet À propos : signature vérifiée par Windows, hors ligne ; ouverture du seul site officiel, adresse fixée dans le binaire. | WCL-028 |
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
| Fichier de réglages (`%APPDATA%\Wildya\CPS Limiter\config.json`) | Valeurs hors bornes, fichier corrompu | Chaque champ validé au chargement par les mêmes règles que `set_config` ; valeur invalide ou champ inconnu remplacé par la valeur par défaut, les autres gardés ; fichier illisible renommé `config.corrupt.json`, réglages par défaut, et signalé. Écriture par fichier temporaire renommé : jamais de fichier à moitié écrit. |
| Fichier de préférences (`preferences.json`) | Valeurs hors bornes, fichier corrompu | Mêmes règles que le fichier de réglages. La case « Lancer au démarrage de Windows » suit le registre, pas le fichier. |
| Démarrage avec Windows | Persistance au-delà de ce que le joueur a choisi | Une seule valeur dans la clé `Run` de l'utilisateur, écrite seulement quand le joueur coche la case et supprimée quand il la décoche ; aucun service, aucune tâche planifiée, aucune clé machine. |
| Commandes de l'interface | Appel avec des valeurs arbitraires | Validation côté Rust de chaque champ, jamais côté interface seulement. `open_website` ne prend aucun argument : l'interface ne peut pas faire ouvrir une autre adresse. `open_release_notes` n'ouvre que la page d'une version du dépôt, d'après la version de l'exécutable ou celle du manifeste, réduite aux chiffres, lettres, points et tirets. |
| Mises à jour (WCL-040) | Installeur remplacé par un tiers ; retour forcé à une ancienne version | Manifeste lu en HTTPS sur GitHub. Avant toute installation, le plugin updater vérifie la signature minisign de l'installeur avec la clé publique embarquée, et que la version signée est la version annoncée (`requireSignedVersion`) ; seule une version plus récente est acceptée. Clé privée dans les secrets de la CI, jamais dans le dépôt. La release vérifie la signature avant de publier (`scripts/verify-update-signature.mjs`). |
| Événements injectés | Contournement ou pollution des statistiques | Ignorés et signalés (D4). |
| Interface web | Contenu distant | Aucun contenu distant chargé. La fenêtre refuse toute navigation hors de l'interface embarquée (`on_navigation`) : un lien ou un script injecté ne peut pas y ouvrir une autre page. Les capacités Tauri ne valent que pour l'interface embarquée. |
| Instance multiple | Deux hooks concurrents | Instance unique. |

## Événements et données

- **Ce qui est traité** : type d'événement souris, bouton, instant, drapeaux d'injection, processus au premier plan.
- **Ce qui est conservé** : compteurs et appuis récents, en mémoire uniquement, effacés à la fermeture ou à la réinitialisation.
- **Ce qui est écrit sur le disque** : dans `%APPDATA%\Wildya\CPS Limiter`, les réglages (`config.json`), les préférences (`preferences.json`), un fichier illisible mis de côté (`*.corrupt.json`) et le marqueur de la première fermeture (`tray-notice-shown`, vide). Dans le registre, la valeur `Run` si le joueur l'a choisie. La marque `update-restart` (vide) laissée par « Redémarrer maintenant », effacée au lancement suivant. L'installeur d'une mise à jour, dans `%TEMP%`, retiré au lancement suivant. Aucun journal, aucun horodatage de clic.
- **Ce qui sort du PC** : rien. Une seule requête, désactivable (Paramètres, Général, « Rechercher les mises à jour ») : la lecture de `latest.json` sur la dernière release du dépôt GitHub, 30 s après le lancement puis toutes les 6 h, et le téléchargement de l'installeur s'il y a une version plus récente. Rien n'est envoyé, ni version installée ni identifiant : GitHub voit l'adresse IP et l'agent `tauri-plugin-updater/2.14.1`. Pas de télémétrie, pas de rapport de plantage automatique.

## Confidentialité

L'application ne connaît pas le pseudo du joueur, ne lit pas le jeu, n'enregistre pas la position du curseur et ne garde pas l'historique des clics. Un joueur peut supprimer toute trace en désinstallant l'application et en supprimant `%APPDATA%\Wildya\CPS Limiter`.

## Signature et intégrité

- Binaires Windows signés Authenticode, horodatés, avant la première version stable. Décision du 13 décembre 2026 (Q7) : signature câblée, activée quand le signataire et le service seront choisis ; une préversion peut sortir sans signature.
- Signature faite par un service de signature dans le cloud, appelé par la CI de release. **Aucune clé privée ni aucun certificat dans le dépôt**, ni dans un artefact de build : la commande du service est une variable du dépôt, ses identifiants un secret.
- Chaque build vérifie les signatures des fichiers publiés : valides, intégrées, horodatées, au nom de l'éditeur attendu. Une version stable échoue sans elles.
- Secrets dans les secrets du dépôt tant qu'il est privé : GitHub Free n'offre pas d'environnement protégé sur un dépôt privé. Ils passent dans l'environnement `release`, protégé par une validation manuelle, quand le dépôt devient public (v1.0.0).
- `SHA256SUMS.txt` publié avec chaque release, revérifié par la CI ; procédure des joueurs dans [INSTALLATION.md](../user/INSTALLATION.md#vérifier-le-téléchargement).
- Mises à jour signées à part, par la clé de mise à jour de Tauri (minisign) : clé publique dans `tauri.conf.json`, clé privée et mot de passe dans les secrets de la CI, créés par le mainteneur ([RELEASE.md](../deployment/RELEASE.md#clé-de-mise-à-jour)). Cette signature vaut aussi pour une préversion sans Authenticode.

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

- signature Authenticode dès la première version publique ;
- pas de compression ni d'obfuscation de l'exécutable ;
- soumission des binaires aux éditeurs d'antivirus en cas de faux positif ;
- documentation publique de ce que fait le hook (ce document).

## Audit WCL-036

Fait le 12 décembre 2026 sur `develop` et le build release de la branche. À refaire avant la release candidate (WCL-043) : depuis, WCL-040 a ajouté la vérification des mises à jour, seule requête réseau de l'application.

| Point | Méthode | Résultat |
| --- | --- | --- |
| Dépendances Rust | `cargo deny --all-features check` | Avis, retraits, licences et sources : aucun problème. Avertissements seulement : doublons de versions venus de Tauri (`getrandom`, `hashbrown`, `windows-sys`, `zbus`…), sans action possible de notre côté. |
| Dépendances npm | `npm audit` et `npm audit --omit=dev` | 0 vulnérabilité. |
| Code livré | Revue et recherche dans `crates/` et `src-tauri/` | Un seul hook, `WH_MOUSE_LL` ; Raw Input souris seulement ; aucun `SendInput`, `keybd_event` ni `mouse_event` ; processus ouverts en `PROCESS_QUERY_LIMITED_INFORMATION` seulement ; aucune lecture de mémoire, aucune DLL, aucune requête réseau. Inventaire des appels dans [Permissions](#windows). |
| Exécutable release | Table d'imports (`dumpbin /imports`) | Importe `SendInput`, `GetAsyncKeyState` et `GetKeyboardState`, tous trois depuis `tao`. Le premier sert au contournement de `set_focus`, que l'application appelait : **corrigé**, la fenêtre demande maintenant le premier plan par `SetForegroundWindow` seul, et `clippy.toml` interdit `set_focus`. Les deux autres lisent les touches reçues par la fenêtre de l'application. |
| Capacités Tauri et CSP | Relecture de `capabilities/main.json` et `tauri.conf.json` | Conformes aux tableaux ci-dessus. Ajout : navigation limitée à l'interface embarquée. |
| Secrets | Gitleaks sur tout l'historique (workflow Security lancé à la main) | Voir la pull request de WCL-036. |

# Sécurité et confidentialité

> **Cible V1.** Ce document fixe les engagements de sécurité du produit. Chaque point est vérifié par l'audit WCL-036 avant la release candidate.

Un hook souris global est, techniquement, ce qu'utilise un logiciel espion. L'application doit donc être irréprochable sur ce qu'elle fait, ce qu'elle garde et ce qu'elle signe, et le dire clairement.

## Engagements

| Engagement | Comment il est tenu |
| --- | --- |
| Aucun driver noyau | Hook en mode utilisateur uniquement (D1). |
| Aucune injection dans le jeu | Détection du premier plan par le nom du processus et la classe de fenêtre ; aucune DLL chargée dans Minecraft, aucune lecture de sa mémoire ou de ses fichiers. |
| Aucun clic fabriqué | Le moteur ne peut que transmettre ou supprimer un événement réel. `SendInput` n'est jamais appelé. |
| Clavier jamais observé | Aucun hook clavier, aucun Raw Input clavier. |
| Aucune dissimulation | Fenêtre et icône visibles, nom de processus explicite, aucun masquage aux outils système ou aux anticheats. |
| Aucun service persistant | Pas de service Windows, pas de tâche planifiée. Le démarrage automatique passe par la clé `Run` de l'utilisateur, désactivable dans les paramètres. |
| Droits minimaux | Installation par utilisateur, sans administrateur. L'élévation n'est demandée que sur action explicite du joueur (Minecraft lancé en administrateur). |

## Permissions

### Windows

| API | Usage | Données lues |
| --- | --- | --- |
| `SetWindowsHookExW(WH_MOUSE_LL)` | Décider pour chaque appui | Type d'événement, drapeaux d'injection. Les coordonnées du curseur sont ignorées. |
| `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` | Savoir si Minecraft est au premier plan | Identifiant de fenêtre |
| `GetWindowThreadProcessId`, `QueryFullProcessImageNameW`, `GetClassNameW` | Reconnaître Minecraft | Nom de l'exécutable et classe de la fenêtre au premier plan. Jamais le titre de fenêtre, jamais d'autres processus. |
| `RegisterRawInputDevices` (souris, `RIDEV_INPUTSINK`) | Chien de garde du hook | Présence d'appuis, en lecture seule |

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

Aucune autre permission : `build.rs` déclare les dix commandes de l'application, toute autre commande est refusée par Tauri (vérifié : `plugin:fs|read_file` répond « not allowed by ACL »). Pas de `core:default`, pas de plugin de fichiers, de shell, de HTTP ni de presse-papiers. Le plugin de notifications (WCL-029) n'est appelé que depuis le Rust : aucune de ses permissions n'est accordée à l'interface (vérifié : `plugin:notification|notify` répond « not allowed »). L'interface est servie par le protocole interne de Tauri, l'API globale `window.__TAURI__` est désactivée et les prototypes JavaScript sont gelés (`freezePrototype`).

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
| Commandes de l'interface | Appel avec des valeurs arbitraires | Validation côté Rust de chaque champ, jamais côté interface seulement. `open_website` ne prend aucun argument : l'interface ne peut pas faire ouvrir une autre adresse. |
| Mises à jour | Binaire remplacé par un tiers | Mise à jour signée (minisign), clé publique embarquée, vérifiée avant installation. |
| Événements injectés | Contournement ou pollution des statistiques | Ignorés et signalés (D4). |
| Interface web | Contenu distant | Aucun contenu distant chargé. |
| Instance multiple | Deux hooks concurrents | Instance unique. |

## Événements et données

- **Ce qui est traité** : type d'événement souris, bouton, instant, drapeaux d'injection, processus au premier plan.
- **Ce qui est conservé** : compteurs et appuis récents, en mémoire uniquement, effacés à la fermeture ou à la réinitialisation.
- **Ce qui est écrit sur le disque** : les réglages. En option, un journal technique local sans aucun horodatage de clic (états du moteur, erreurs).
- **Ce qui sort du PC** : rien en V1. Pas de télémétrie, pas de rapport de plantage automatique. La vérification de mise à jour, quand elle existera, ne transmettra que la version installée.

## Confidentialité

L'application ne connaît pas le pseudo du joueur, ne lit pas le jeu, n'enregistre pas la position du curseur et ne garde pas l'historique des clics. Un joueur peut supprimer toute trace en désinstallant l'application et en supprimant `%APPDATA%\Wildya\CPS Limiter`.

## Signature et intégrité

- Binaires Windows signés Authenticode au nom de Wildya Network, horodatés.
- Signature faite par un service de signature dans le cloud, appelé par la CI de release. **Aucune clé privée ni aucun certificat dans le dépôt**, ni dans un artefact de build.
- Secrets de signature dans les secrets GitHub de l'environnement `release`, protégé (validation manuelle).
- `SHA256SUMS.txt` publié avec chaque release.
- L'identité exacte du signataire (Q7) est à trancher avant la phase de release.

## Chaîne d'approvisionnement

- Dépendances Rust auditées par `cargo audit` et `cargo deny` (licences, sources, doublons).
- Dépendances npm verrouillées (`npm ci`) et auditées.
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

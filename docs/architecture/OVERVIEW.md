# Architecture · vue d'ensemble

> **Architecture cible.** Elle découle de l'[ADR-001](../adr/ADR-001.md) ; aucun code n'est encore écrit. Les diagrammes seront mis à jour à chaque écart entre ce document et l'implémentation.

## Principes

1. **Trois blocs séparés** : la logique de limitation, l'interception Windows et l'interface ne se connaissent que par des interfaces étroites.
2. **Le hook ne fait que décider.** Pas d'allocation, pas de verrou, pas d'entrée-sortie dans le callback : Windows retire un hook trop lent.
3. **Le moteur vit sans l'interface.** Fenêtre fermée ou interface plantée, le filtrage continue.
4. **Rien n'est retardé ni fabriqué.** Le moteur répond « transmettre » ou « supprimer », jamais « plus tard ».

## Structure du dépôt

La structure du PRD est indicative ; elle est adaptée sur un point : la logique de limitation est une crate Rust à part, sans dépendance Windows. Elle se teste sur n'importe quel système (CI Linux rapide et peu coûteuse), et elle ne peut pas appeler Win32 ou Tauri par erreur.

```text
wildya-cps-limiter/
├── apps/
│   └── desktop/
│       ├── src/                 # Interface React + TypeScript
│       │   ├── components/      # Barre de titre, navigation, modale ; ui/ : composants du design system
│       │   ├── pages/           # Tableau de bord, Clics, Limiteur
│       │   ├── state/           # Magasin de l'hôte (useSyncExternalStore), phases, thème
│       │   ├── i18n/            # Chaînes de l'interface (fr.ts)
│       │   ├── services/        # Appels de commandes et abonnements Tauri
│       │   ├── styles/          # Jetons CSS du design system
│       │   └── types/           # Types partagés, générés depuis Rust
│       └── src-tauri/           # Hôte Tauri 2
│           ├── src/
│           │   ├── commands/    # Commandes exposées à l'interface
│           │   ├── events/      # Instantanés et changements d'état poussés à l'interface
│           │   ├── config/      # Lecture, validation et écriture des réglages
│           │   ├── stats/       # Thread de statistiques
│           │   └── tray/        # Icône, menu et notifications
│           ├── capabilities/    # Permissions Tauri minimales
│           └── tauri.conf.json
├── crates/
│   ├── cps-engine/              # Logique pure : fenêtre, lissage, debounce, statistiques
│   └── win-input/               # Hook WH_MOUSE_LL, détection du premier plan, chien de garde
├── docs/
├── .github/
└── Cargo.toml                   # Espace de travail Rust
```

## Modules

| Module | Rôle | Dépend de | Ne doit jamais |
| --- | --- | --- | --- |
| `cps-engine` | Décider pour chaque appui : transmettre ou supprimer, avec la raison. Agréger les statistiques. | Rien (bibliothèque standard) | Lire l'horloge lui-même, allouer dans `on_press`, utiliser `unsafe` |
| `win-input` | Installer le hook, horodater, lire le périmètre, appeler le moteur, publier les décisions. Surveiller le hook. | `cps-engine`, `windows-sys` | Toucher au clavier, injecter un événement, bloquer un relâchement |
| `src-tauri` | Démarrer et arrêter l'entrée, porter les réglages, pousser les instantanés, gérer la zone de notification. | `win-input`, `cps-engine`, Tauri 2 | Faire passer un événement de clic par le thread de l'interface |
| `src` (React) | Afficher et régler. | API Tauri | Contenir de la logique de limitation |

## Architecture globale

```mermaid
flowchart LR
  Mouse["Souris"] --> Stack["Pile d'entrée<br/>Windows"]
  Stack -->|chaque événement souris| Hook

  subgraph Input["crates/win-input · thread hook dédié"]
    Hook["Callback WH_MOUSE_LL<br/>horodatage QPC"]
    Scope["Périmètre<br/>booléen atomique"]
    Watch["Chien de garde<br/>Raw Input"]
  end

  subgraph Engine["crates/cps-engine"]
    Lim["Limiter<br/>debounce · fenêtre 1 s · lissage"]
  end

  Fg["Premier plan<br/>EVENT_SYSTEM_FOREGROUND"] --> Scope
  Scope -.-> Hook
  Watch -.->|réinstalle si muet 500 ms| Hook
  Hook <-->|appui · Pass ou Block| Lim
  Hook -->|transmis| Game["Minecraft<br/>file de messages"]

  subgraph Host["apps/desktop/src-tauri"]
    Ring["File SPSC<br/>sans verrou"] --> Stats["Thread<br/>statistiques"]
    Stats --> Tray["Zone de<br/>notification"]
    Cfg["Réglages<br/>%APPDATA%"]
  end

  subgraph UI["apps/desktop/src · WebView2"]
    React["Interface React"]
  end

  Hook -->|décision horodatée| Ring
  Stats -->|instantané 30 Hz| React
  React -->|commandes| Cfg
  Cfg -.->|valeurs atomiques| Hook
```

## Flux de données

1. Windows appelle le callback du hook pour chaque événement souris. Les mouvements et la molette repartent aussitôt ; seuls les appuis et relâchements des boutons limités sont examinés.
2. Le callback horodate l'événement (QPC), lit le périmètre et les réglages (valeurs atomiques), puis appelle `cps-engine`.
3. Selon la décision, il renvoie la main à Windows (transmis) ou une valeur non nulle (supprimé).
4. Il pousse un enregistrement de quelques octets dans une file SPSC préallouée. Si la file est pleine, l'enregistrement est perdu et compté ; la décision, elle, a déjà été appliquée.
5. Le thread de statistiques vide la file, met à jour les compteurs et la fenêtre d'affichage, et pousse un instantané à l'interface 30 fois par seconde au plus.
6. L'interface n'envoie que des commandes (changer un réglage, réinitialiser, activer). Les réglages validés sont publiés au hook par valeurs atomiques.

## Communication frontend et backend

Le contrat est implémenté (WCL-012) : types dans [`contract.rs`](../../apps/desktop/src-tauri/src/contract.rs), commandes dans [`commands.rs`](../../apps/desktop/src-tauri/src/commands.rs), service TypeScript dans [`services/host.ts`](../../apps/desktop/src/services/host.ts).

```mermaid
sequenceDiagram
  autonumber
  participant UI as Interface React
  participant Host as Hôte Tauri
  participant Stats as Thread stats
  participant Hook as Thread hook

  UI->>Host: get_state()
  Host-->>UI: État complet (réglages, statut, totaux, version)
  UI->>Host: subscribe_snapshots(channel)
  Host-->>UI: status (tout de suite)
  loop 30 fois par seconde au plus, quand quelque chose change
    Stats-->>UI: snapshot (CPS, appuis récents, totaux)
  end
  UI->>Host: set_config({ limit: 17 })
  Host->>Host: Valide chaque champ
  Host->>Hook: Publie la limite (atomique)
  Host-->>UI: Réglages appliqués, ou champ refusé
  Hook->>Stats: Décisions (file SPSC)
  Note over Hook,Stats: Le hook ne parle jamais à l'interface directement
  Host-->>UI: status (Minecraft détecté, hook rétabli…)
```

| Commande | Arguments | Réponse |
| --- | --- | --- |
| `get_state` | — | `AppState` : réglages, préférences, statut, totaux de session, version |
| `set_config` | `patch: ConfigPatch` (champs présents seulement) | `Config` appliquée, ou rejet `ConfigError { field, message }` |
| `set_enabled` | `enabled: boolean` | `Status` (installe ou retire le hook à partir de WCL-031) |
| `reset_stats` | — | `SessionTotals` remis à zéro ; la fenêtre d'une seconde du moteur est conservée |
| `subscribe_snapshots` | `channel: Channel<HostMessage>` | Rien ; les messages arrivent sur le canal |
| `relaunch_elevated` | — | L'application se relance en administrateur, ou rejet avec un message (refus UAC, déjà élevée) |
| `trial_press` | `press: TrialPress` (bouton, appui ou relâchement, instant de la fenêtre) | `Reason` de l'appui selon les réglages en vigueur, `null` pour un relâchement ; moteur à part, hors session |
| `set_preferences` | `patch: PreferencesPatch` (champs présents seulement) | `Preferences` appliquées, ou rejet `ConfigError` (limite par défaut hors bornes, registre refusé) |
| `get_about` | — | `About` : version, build (commit, plateforme), signature de l'exécutable vérifiée par Windows et son signataire |
| `open_website` | — | Ouvre le site officiel dans le navigateur par défaut |
| `check_update` | — | `UpdateInfo` (version, installable) si une version plus récente existe, `null` sinon, ou rejet avec un message. Pour une installation, la mise à jour est téléchargée et sa signature vérifiée avant la réponse |
| `install_update` | — | Installe la mise à jour prête : le limiteur se ferme, l'installeur passe en mode passif et le relance avec sa fenêtre et les réglages en cours. Rejet si aucune n'est prête |
| `open_release_notes` | `next: boolean` | Ouvre la page GitHub de la version installée, ou de la version trouvée. Avec le site officiel, les seules adresses que l'application ouvre |

Le canal porte un seul type de message, `HostMessage`, étiqueté par `kind` :

| `kind` | Contenu | Quand |
| --- | --- | --- |
| `status` | Moteur (arrêté, démarrage, actif, en veille, dégradé, erreur), Minecraft (absent, détecté, version non prise en charge) avec l'exécutable et la version lue dans le titre de la fenêtre, élévation, clics injectés vus, jeu hors d'atteinte (UIPI), réinstallations du hook depuis l'activation, version plus récente trouvée | À l'abonnement, puis à chaque changement |
| `config` | Réglages en vigueur | Après chaque changement accepté, d'où qu'il vienne : la zone de notification change aussi le mode |
| `snapshot` | CPS détectés, transmis et bloqués sur 1 s, appuis arrivés depuis le précédent (numéro, instant, bouton, raison, écart, et le contexte de la décision : transmis sur la seconde, limite et debounce en vigueur, écart qui a causé un rebond ou un même tick), totaux et début de session, temps passé dans le hook (diagnostic, non affiché) | 30 fois par seconde au plus, seulement si un appui est arrivé ou si les CPS ont changé |

Choix et garanties :

- **Un canal plutôt que des événements Tauri.** Le statut passe par le même canal que les instantanés : l'interface n'a pas besoin des permissions d'écoute d'événements, et les messages arrivent dans l'ordre d'envoi.
- **Validation côté Rust.** `ConfigPatch` refuse les champs inconnus et les valeurs hors type à la désérialisation (rejet texte de Tauri) ; `Config::apply` vérifie ensuite les bornes (limite 1–20, debounce 0–10 ms) et renvoie le champ fautif. Un refus laisse les réglages inchangés.
- **Cadence.** Un thread dédié cadence les instantanés : deux envois sont toujours séparés d'au moins 1/30 s ; après un retard (veille de Windows), il repart sans rattraper.
- **Abonnés.** Un canal dont la fenêtre a été détruite est oublié au premier envoi qui échoue.
- **Types générés.** `cargo test -p wcl-desktop` écrit les types TypeScript dans `apps/desktop/src/types/generated/` (ts-rs). Ils sont versionnés ; la CI échoue s'ils ne correspondent plus au Rust. Un changement de contrat casse donc la compilation de l'interface, pas son exécution.
- **Commandes autorisées nommément.** `build.rs` déclare les dix commandes ; chacune a sa permission dans la capacité de la fenêtre principale ([SECURITY.md](../security/SECURITY.md#tauri)). Toute autre commande est refusée par Tauri.

Le moteur est branché (WCL-031) : l'hôte installe le hook au lancement, `set_enabled` l'installe ou le retire, et les instantanés portent les appuis réels lus dans la file du hook. Les réglages sont enregistrés dans `%APPDATA%\Wildya\CPS Limiter\config.json` à chaque changement accepté.

Les préférences (WCL-028) sont dans `preferences.json`, à côté, avec les mêmes règles de chargement et d'écriture. Elles décident du lancement :

- **Défauts de lancement.** Le mode, la limite et le périmètre par défaut remplacent ceux de `config.json` à chaque lancement (« Utilisé à chaque lancement ») ; le lissage, le debounce et les boutons gardent la dernière valeur. « Réglages par défaut » de la page Limiteur rétablit ces défauts. La relance en administrateur fait exception : elle continue la session, enregistre les réglages en cours juste avant et les reprend tels quels.
- **Filtrage au lancement.** Désactivé, le hook n'est pas installé tant que le joueur n'active pas le limiteur.
- **Fenêtre cachée.** L'application démarre dans la zone de notification si Windows l'a lancée (`--autostart`) ou si « Lancer minimisé » est coché ; la fenêtre principale n'est créée qu'à son ouverture (`"create": false` dans `tauri.conf.json`). Démarrée cachée, l'application n'a donc aucun processus WebView2 : 2 Mo de mémoire privée au lieu d'une centaine. Une relance en administrateur montre toujours la fenêtre.
- **Fermeture.** « Réduire dans la zone de notification » décoché, fermer la fenêtre quitte l'application.
- **Démarrage avec Windows.** Valeur `Wildya CPS Limiter` de `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, qui lance l'exécutable avec `--autostart`. Le registre fait foi : la case reflète la valeur au lancement, et un exécutable déplacé met la valeur à jour. Le registre est écrit avant le fichier : si Windows refuse, rien ne change et le joueur voit pourquoi.

Les préférences d'affichage (clics bloqués affichés, durée d'historique de 1, 2 ou 5 min) et le thème restent dans la WebView : ils ne changent rien au moteur.

## Zone de notification

L'icône vit tant que l'application tourne, fenêtre ouverte ou non ([`tray.rs`](../../apps/desktop/src-tauri/src/tray.rs), WCL-029).

- **Icône et infobulle.** Quatre fois par seconde, l'état de l'hôte est relu (statut, réglages, CPS de la dernière seconde) et l'icône, l'infobulle ou le menu ne sont touchés que s'ils ont changé. Ce rafraîchissement tourne sur le thread principal : un thread `wcl-tray` le poste sans jamais l'attendre. Tauri ne modifie le menu et l'icône que sur le thread principal et fait attendre l'appelant ; quand ce thread attendait en tenant un verrou que le menu voulait aussi, choisir « Ouvrir » dans le menu bloquait l'application (trouvé en jeu, WCL-035). Les cinq icônes (actif, limitation, No Debounce, en veille, désactivé) suivent la même règle que la phase de l'interface (`phaseOf`). Les PNG 32 × 32 sont rendus depuis les SVG voisins (`icons/tray/`) et décodés à la compilation.
- **Menu natif.** CPS actuel (grisé), Ouvrir, Limiteur activé, Changer de mode (Smart avec la limite, No Debounce), Quitter. Le menu appelle les mêmes fonctions de l'hôte que les commandes ; la fenêtre ouverte l'apprend par le canal (`status`, `config`). Quitter passe par la sortie normale, qui retire le hook.
- **Notification de première fermeture.** Fermer la fenêtre pour la première fois affiche une notification Windows (« Toujours actif en arrière-plan ») ; un fichier témoin `tray-notice-shown`, à côté des réglages, empêche de la répéter. Le plugin de notifications de Tauri n'est appelé que depuis le Rust.
- **Notifications d'état système (WCL-030).** « Écoute souris rétablie » quand le nombre de réinstallations du hook augmente, « Filtrage arrêté » quand le moteur passe en erreur. Elles partent seulement si la fenêtre n'a pas le focus (sinon le bandeau suffit), et au plus une par minute et par genre : un jeu qui rame peut faire retirer le hook plusieurs fois de suite.
- **Infobulle de création.** L'icône est créée avec le seul nom de l'application : Windows 11 garde cette première infobulle dans le nom accessible de l'icône, devant l'infobulle courante, et un état y deviendrait faux.

## État de l'interface

Un seul magasin par fenêtre ([`hostStore.ts`](../../apps/desktop/src/state/hostStore.ts)) charge l'état initial, s'abonne au canal de l'hôte et remplace sa vue à chaque message. Les composants le lisent par `useSyncExternalStore` ; ceux qui n'ont besoin que d'une valeur simple passent par un sélecteur et ne rendent que si elle change. Aucune bibliothèque d'état : le flux est à sens unique (hôte vers interface) et les commandes renvoient la valeur acceptée par le Rust, que le magasin applique telle quelle. L'historique des appuis est borné à la durée gardée (2 min par défaut, réglable dans les statistiques).

Un bandeau en haut de la zone principale signale ce qui empêche le filtrage ; un seul à la fois, le plus grave gagne : filtrage arrêté (relancer), Minecraft en administrateur (relancer le limiteur en administrateur), écoute rétablie (jusqu'à « Masquer »), clics injectés dans les 10 dernières secondes (voir dans Clics, masquer). Activer le limiteur depuis l'erreur relance l'entrée.

Le thème est une préférence d'affichage, gardée dans la WebView (`localStorage`) et appliquée par `data-theme` sur `<html>` ; « Système » suit Windows en direct.

## Cycle de vie du moteur

```mermaid
stateDiagram-v2
  state "Arrêté" as Arrete
  state "Démarrage" as Demarrage
  state "En service" as Service {
    state "Actif" as Actif
    state "En veille" as EnVeille
    [*] --> Actif
    Actif --> EnVeille: Minecraft quitte le premier plan
    EnVeille --> Actif: Minecraft revient
  }
  state "Dégradé" as Degrade
  state "Erreur" as Erreur
  state "Arrêt en cours" as Arret

  [*] --> Arrete
  Arrete --> Demarrage: lancement ou set_enabled(true)
  Demarrage --> Service: hook installé
  Demarrage --> Erreur: installation refusée
  Service --> Degrade: hook muet 500 ms, Raw Input voit des appuis
  Degrade --> Service: hook réinstallé
  Degrade --> Erreur: réinstallation impossible
  Service --> Arret: set_enabled(false) ou Quitter
  Erreur --> Arret: Quitter
  Arret --> Arrete: hook retiré, souris rendue à Windows
```

- **En veille** : le hook reste installé mais laisse tout passer sans rien enregistrer (périmètre Minecraft, jeu absent du premier plan).
- **Dégradé** : un bandeau et une notification préviennent le joueur pendant la réinstallation.
- **Arrêt** : `UnhookWindowsHookEx`, puis fin du thread. Aucun bouton ne peut rester enfoncé : les relâchements n'ont jamais été bloqués.
- Après une sortie de veille de Windows, l'état du moteur est remis à zéro (fenêtre vide).
- **Plantage** : en release, un `panic` arrête le processus (`panic = "abort"`). Windows retire alors le hook avec le thread qui l'a installé : la souris n'attend plus rien de lui. Vérifié par `crates/win-input/tests/crash.rs`.

## Threads

| Thread | Contenu | Contraintes |
| --- | --- | --- |
| Hook | Boucle de messages, callback `WH_MOUSE_LL`, hook de premier plan, chien de garde Raw Input | Aucune allocation, aucun verrou, aucune E/S dans le callback ; budget 50 µs |
| Statistiques | Vide la file SPSC, agrège, pousse les instantanés | Peut allouer ; ne bloque jamais le hook |
| Principal Tauri | Fenêtre, zone de notification, commandes | La fenêtre est détruite à la fermeture (WebView libérée) |

Une seule instance de l'application peut tourner (plugin `single-instance`) : deux hooks se feraient concurrence.

## Pour aller plus loin

- [INPUT_ENGINE.md](INPUT_ENGINE.md) : interception, horloge, périmètre, chien de garde, limites.
- [CPS_ALGORITHM.md](CPS_ALGORITHM.md) : règles de décision, exemples, cas limites.
- [SECURITY.md](../security/SECURITY.md) : permissions et surface d'attaque.

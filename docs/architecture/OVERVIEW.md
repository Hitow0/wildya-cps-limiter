# Architecture · vue d'ensemble

> Architecture en place, décidée par l'[ADR-001](../adr/ADR-001.md). Tout écart entre ce document et le code est à corriger dans la même pull request.

## Principes

1. **Trois blocs séparés** : la logique de limitation, l'écoute de la souris et l'interface ne se connaissent que par des interfaces étroites.
2. **L'écoute ne fait que décider.** Pas d'allocation, pas de verrou, pas d'entrée-sortie pendant une décision : Windows et macOS coupent un filtre trop lent.
3. **Le moteur vit sans l'interface.** Fenêtre fermée ou interface plantée, le filtrage continue.
4. **Rien n'est retardé ni fabriqué.** Le moteur répond « transmettre » ou « supprimer », jamais « plus tard ».

## Structure du dépôt

La structure du PRD est indicative ; elle est adaptée sur un point : la logique de limitation est une crate Rust à part, sans dépendance à un système. Elle se teste partout, et elle ne peut pas appeler le système ou Tauri par erreur.

```text
wildya-cps-limiter/
├── apps/
│   └── desktop/
│       ├── src/                 # Interface React + TypeScript
│       │   ├── App.tsx          # La page unique et les paramètres
│       │   ├── text.ts          # Tous les textes de l'interface
│       │   ├── components/      # Barre de titre, statut, compteur, graphe, mode, paramètres ; ui/ : design system
│       │   ├── state/           # Magasin de l'hôte (useSyncExternalStore), thème
│       │   ├── services/        # Appels de commandes et abonnement Tauri
│       │   ├── styles/          # Jetons CSS du design system
│       │   └── types/           # Types du contrat, générés depuis Rust
│       └── src-tauri/           # Hôte Tauri 2
│           ├── src/
│           │   ├── contract.rs  # Types échangés avec l'interface, bornes des réglages
│           │   ├── commands.rs  # Commandes exposées à l'interface
│           │   ├── host.rs      # État de l'application, démarrage et arrêt de l'écoute
│           │   ├── session.rs   # CPS et instantanés
│           │   ├── store.rs     # Lecture et écriture des réglages
│           │   ├── tray.rs      # Icône, menu et notifications
│           │   ├── autostart.rs # Lancement au démarrage, par système
│           │   └── update.rs    # Mises à jour signées
│           ├── capabilities/    # Permissions Tauri minimales
│           └── tauri.conf.json
├── crates/
│   ├── cps-engine/              # Logique pure : Smart CPS, Debounce, CPS sur une seconde
│   └── mouse-input/             # Écoute de la souris : windows/, linux/, macos/ et le code commun
├── docs/
├── .github/
└── Cargo.toml                   # Espace de travail Rust
```

## Modules

| Module | Rôle | Dépend de | Ne doit jamais |
| --- | --- | --- | --- |
| `cps-engine` | Décider pour chaque appui : transmettre ou supprimer, avec la raison. | Rien (bibliothèque standard) | Lire l'horloge lui-même, allouer pendant une décision, utiliser `unsafe` |
| `mouse-input` | Écouter la souris du système, horodater, lire le périmètre, appeler le moteur, publier les décisions. | `cps-engine`, `windows-sys` ou `evdev` et `x11rb` ou `core-graphics` | Toucher au clavier, fabriquer un clic, bloquer un relâchement |
| `src-tauri` | Démarrer et arrêter l'entrée, porter les réglages, pousser les instantanés, gérer la zone de notification. | `mouse-input`, `cps-engine`, Tauri 2 | Faire passer un événement de clic par le thread de l'interface |
| `src` (React) | Afficher et régler. | API Tauri | Contenir de la logique de limitation |

## Architecture globale

Le schéma montre Windows. Sous Linux et macOS, seul le premier bloc change : souris prise par evdev et recréée par uinput, ou `CGEventTap` ([INPUT_ENGINE.md](INPUT_ENGINE.md)).

```mermaid
flowchart LR
  Mouse["Souris"] --> Stack["Pile d'entrée<br/>Windows"]
  Stack -->|chaque événement souris| Hook

  subgraph Input["crates/mouse-input · thread dédié"]
    Hook["Callback WH_MOUSE_LL<br/>horodatage QPC"]
    Scope["Périmètre<br/>booléen atomique"]
    Watch["Chien de garde<br/>Raw Input"]
  end

  subgraph Engine["crates/cps-engine"]
    Lim["Limiter<br/>Smart CPS ou Debounce"]
  end

  Fg["Premier plan<br/>EVENT_SYSTEM_FOREGROUND"] --> Scope
  Scope -.-> Hook
  Watch -.->|réinstalle si muet 500 ms| Hook
  Hook <-->|appui · Pass ou Block| Lim
  Hook -->|transmis| Game["Minecraft<br/>file de messages"]

  subgraph Host["apps/desktop/src-tauri"]
    Ring["File SPSC<br/>sans verrou"] --> Stats["Thread<br/>statistiques"]
    Stats --> Tray["Zone de<br/>notification"]
    Cfg["Réglages<br/>fichier JSON"]
  end

  subgraph UI["apps/desktop/src · WebView"]
    React["Interface React"]
  end

  Hook -->|décision horodatée| Ring
  Stats -->|instantané 30 Hz| React
  React -->|commandes| Cfg
  Cfg -.->|valeurs atomiques| Hook
```

## Flux de données

1. Windows appelle le callback du hook pour chaque événement souris. Les mouvements et la molette repartent aussitôt ; seuls les appuis et relâchements des boutons filtrés sont examinés.
2. Le callback horodate l'événement (QPC), lit le périmètre et les réglages (valeurs atomiques), puis appelle `cps-engine`.
3. Selon la décision, il renvoie la main à Windows (transmis) ou une valeur non nulle (supprimé).
4. Il pousse un enregistrement de quelques octets dans une file SPSC préallouée. Si la file est pleine, l'enregistrement est perdu et compté ; la décision, elle, a déjà été appliquée.
5. Le thread de statistiques vide la file, met à jour les CPS, et pousse un instantané à l'interface 30 fois par seconde au plus.
6. L'interface n'envoie que des commandes (changer un réglage, activer). Les réglages validés sont publiés au hook par valeurs atomiques.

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
  Host-->>UI: État complet (réglages, statut, version, système)
  UI->>Host: subscribe_snapshots(channel)
  Host-->>UI: status (tout de suite)
  loop 30 fois par seconde au plus, quand quelque chose change
    Stats-->>UI: snapshot (CPS, appuis récents)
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
| `get_state` | — | `AppState` : réglages, préférences, statut, version, système |
| `set_config` | `patch: ConfigPatch` (champs présents seulement) | `Config` appliquée, ou rejet `ConfigError { field, message }` |
| `set_enabled` | `enabled: boolean` | `Status` ; prend ou rend la souris |
| `request_permission` | — | Demande l'autorisation de filtrer (Linux, macOS), puis relance l'écoute ; rejet avec un message si elle est refusée |
| `subscribe_snapshots` | `channel: Channel<HostMessage>` | Rien ; les messages arrivent sur le canal |
| `relaunch_elevated` | — | L'application se relance en administrateur, ou rejet avec un message (refus UAC, déjà élevée) |
| `trial_press` | `press: TrialPress` (bouton, appui ou relâchement, instant de la fenêtre) | `Reason` de l'appui selon les réglages en vigueur, `null` pour un relâchement ; moteur à part, hors CPS |
| `set_preferences` | `patch: PreferencesPatch` (champs présents seulement) | `Preferences` appliquées, ou rejet `ConfigError` (le système refuse le lancement au démarrage) |
| `get_about` | — | `About` : version, build (commit, plateforme), signature de l'exécutable vérifiée par Windows et son signataire |
| `open_website` | — | Ouvre le site officiel dans le navigateur par défaut |
| `check_update` | — | `UpdateInfo` (version, installable) si une version plus récente existe, `null` sinon, ou rejet avec un message. Pour une installation, la mise à jour est téléchargée et sa signature vérifiée avant la réponse |
| `install_update` | — | Installe la mise à jour prête : le limiteur se ferme, l'installeur passe en mode passif et le relance avec sa fenêtre et les réglages en cours. Rejet si aucune n'est prête |
| `open_release_notes` | `next: boolean` | Ouvre la page GitHub de la version installée, ou de la version trouvée. Avec le site officiel, les seules adresses que l'application ouvre |

Le canal porte un seul type de message, `HostMessage`, étiqueté par `kind` :

| `kind` | Contenu | Quand |
| --- | --- | --- |
| `status` | Moteur (arrêté, démarrage, autorisation requise, actif, en veille, dégradé, erreur), Minecraft (absent, détecté, version non prise en charge) et sa version, jeu hors d'atteinte (UIPI), version plus récente trouvée | À l'abonnement, puis à chaque changement |
| `config` | Réglages en vigueur | Après chaque changement accepté, d'où qu'il vienne : la zone de notification change aussi le mode |
| `snapshot` | CPS cliqués, transmis et retirés sur 1 s, appuis arrivés depuis le précédent (numéro, instant, raison) | 30 fois par seconde au plus, seulement si un appui est arrivé ou si les CPS ont changé |

Choix et garanties :

- **Un canal plutôt que des événements Tauri.** Le statut passe par le même canal que les instantanés : l'interface n'a pas besoin des permissions d'écoute d'événements, et les messages arrivent dans l'ordre d'envoi.
- **Validation côté Rust.** `ConfigPatch` refuse les champs inconnus et les valeurs hors type à la désérialisation (rejet texte de Tauri) ; `Config::apply` vérifie ensuite les bornes (limite 10–20, debounce 0–20 ms) et renvoie le champ fautif. Un refus laisse les réglages inchangés.
- **Cadence.** Un thread dédié cadence les instantanés : deux envois sont toujours séparés d'au moins 1/30 s ; après un retard (veille de Windows), il repart sans rattraper.
- **Abonnés.** Un canal dont la fenêtre a été détruite est oublié au premier envoi qui échoue.
- **Types générés.** `cargo test -p wcl-desktop` écrit les types TypeScript dans `apps/desktop/src/types/generated/` (ts-rs). Ils sont versionnés ; la CI échoue s'ils ne correspondent plus au Rust. Un changement de contrat casse donc la compilation de l'interface, pas son exécution.
- **Commandes autorisées nommément.** `build.rs` déclare les treize commandes ; chacune a sa permission dans la capacité de la fenêtre principale ([SECURITY.md](../security/SECURITY.md#tauri)). Toute autre commande est refusée par Tauri.

Les réglages (`config.json`) et les préférences (`preferences.json`) sont enregistrés à chaque changement accepté et repris au lancement : le joueur retrouve son mode, sa limite et son écart.

| Système | Dossier |
| --- | --- |
| Windows | `%APPDATA%\Wildya\CPS Limiter` |
| Linux | `$XDG_CONFIG_HOME/wildya-cps-limiter`, par défaut `~/.config/wildya-cps-limiter` |
| macOS | `~/Library/Application Support/Wildya CPS Limiter` |

Chaque fichier porte un numéro de version. Un fichier de la 1.0.0-rc.1 est repris : « No Debounce » devient Debounce à 0 ms, une limite sous 10 devient 10, le lissage est oublié.

Les préférences décident du lancement :

- **Fenêtre cachée.** L'application démarre dans la zone de notification si le système l'a lancée (`--autostart`) ou si « Démarrer sans ouvrir la fenêtre » est coché ; la fenêtre principale n'est créée qu'à son ouverture (`"create": false` dans `tauri.conf.json`). Démarrée cachée, l'application n'a donc aucun processus WebView2 : 2 Mo de mémoire privée au lieu d'une centaine. Une relance en administrateur montre toujours la fenêtre.
- **Fermeture.** « Rester actif quand je ferme la fenêtre » décoché, fermer la fenêtre quitte l'application.
- **Lancement au démarrage.** Windows : valeur `Wildya CPS Limiter` de `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, qui lance l'exécutable avec `--autostart`. Le registre fait foi : la case reflète la valeur au lancement, et un exécutable déplacé met la valeur à jour. Le registre est écrit avant le fichier : si le système refuse, rien ne change et le joueur voit pourquoi. Linux : `~/.config/autostart/`. macOS : `~/Library/LaunchAgents/`. Mêmes règles.

Le thème reste dans la WebView : il ne change rien au moteur.

## Zone de notification

L'icône vit tant que l'application tourne, fenêtre ouverte ou non ([`tray.rs`](../../apps/desktop/src-tauri/src/tray.rs), WCL-029).

- **Icône et infobulle.** Quatre fois par seconde, l'état de l'hôte est relu (statut, réglages, CPS de la dernière seconde) et l'icône, l'infobulle ou le menu ne sont touchés que s'ils ont changé. Ce rafraîchissement tourne sur le thread principal : un thread `wcl-tray` le poste sans jamais l'attendre. Tauri ne modifie le menu et l'icône que sur le thread principal et fait attendre l'appelant ; quand ce thread attendait en tenant un verrou que le menu voulait aussi, choisir « Ouvrir » dans le menu bloquait l'application (trouvé en jeu, WCL-035). Quatre icônes : actif, limitation, en veille, désactivé. Les PNG 32 × 32 sont rendus depuis les SVG voisins (`icons/tray/`) et décodés à la compilation.
- **Menu natif.** CPS actuel (grisé), Ouvrir, Limiteur activé, Changer de mode (Smart CPS avec la limite, Debounce avec l'écart), Quitter. Le menu appelle les mêmes fonctions de l'hôte que les commandes ; la fenêtre ouverte l'apprend par le canal (`status`, `config`). Quitter passe par la sortie normale, qui rend la souris.
- **Notifications.** « Écoute souris rétablie » quand le système avait coupé l'écoute, « Filtrage arrêté » quand le moteur passe en erreur. Elles partent seulement si la fenêtre n'a pas le focus (sinon le bandeau suffit), et au plus une par minute et par genre : un jeu qui rame peut faire retirer le hook plusieurs fois de suite.
- **Infobulle de création.** L'icône est créée avec le seul nom de l'application : Windows 11 garde cette première infobulle dans le nom accessible de l'icône, devant l'infobulle courante, et un état y deviendrait faux.

## État de l'interface

Un seul magasin par fenêtre ([`hostStore.ts`](../../apps/desktop/src/state/hostStore.ts)) charge l'état initial, s'abonne au canal de l'hôte et remplace sa vue à chaque message. Les composants le lisent par `useSyncExternalStore` ; ceux qui n'ont besoin que d'une valeur simple passent par un sélecteur et ne rendent que si elle change. Aucune bibliothèque d'état : le flux est à sens unique (hôte vers interface) et les commandes renvoient la valeur acceptée par le Rust, que le magasin applique telle quelle. L'historique se limite aux appuis visibles dans le graphe : les 4 dernières secondes.

Un bandeau dit ce qui empêche le filtrage, avec le bouton qui le répare ; un seul à la fois, le plus grave gagne : action refusée, souris non filtrée (réessayer), autorisation manquante (autoriser), Minecraft en administrateur (relancer le limiteur en administrateur), mise à jour (redémarrer ou voir la version).

Le thème est une préférence d'affichage, gardée dans la WebView (`localStorage`) et appliquée par `data-theme` sur `<html>` ; « Système » suit le thème du système en direct.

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
  state "Autorisation requise" as Autorisation
  state "Erreur" as Erreur
  state "Arrêt en cours" as Arret

  [*] --> Arrete
  Arrete --> Demarrage: lancement ou set_enabled(true)
  Demarrage --> Autorisation: Linux et macOS, droits absents
  Autorisation --> Demarrage: le joueur autorise
  Demarrage --> Service: souris écoutée
  Demarrage --> Erreur: écoute refusée
  Service --> Degrade: écoute coupée par le système
  Degrade --> Service: écoute relancée
  Degrade --> Erreur: relance impossible
  Service --> Arret: set_enabled(false) ou Quitter
  Erreur --> Arret: Quitter
  Arret --> Arrete: souris rendue au système
```

- **En veille** : rien n'est filtré ni enregistré (périmètre Minecraft, jeu absent du premier plan). Sous Linux, la souris est rendue au bureau.
- **Dégradé** : la ligne de statut et une notification préviennent le joueur.
- **Arrêt** : la souris est rendue, puis le thread finit. Aucun bouton ne peut rester enfoncé : les relâchements n'ont jamais été bloqués.
- Après une sortie de veille de Windows, l'état du moteur est remis à zéro (fenêtre vide).
- **Plantage** : en release, un `panic` arrête le processus (`panic = "abort"`). Le système reprend alors la souris lui-même. Vérifié sous Windows par `crates/mouse-input/tests/crash.rs`.

## Threads

| Thread | Contenu | Contraintes |
| --- | --- | --- |
| Souris | Écoute, décision, file des événements ; sous Windows, premier plan et chien de garde aussi | Aucune allocation, aucun verrou pendant une décision ; budget 50 µs |
| Premier plan (Linux, macOS) | Fenêtre au premier plan, relue toutes les 100 ms | Publie un booléen atomique |
| Statistiques | Vide la file SPSC, agrège, pousse les instantanés | Peut allouer ; ne bloque jamais l'écoute |
| Principal Tauri | Fenêtre, zone de notification, commandes | La fenêtre est détruite à la fermeture (WebView libérée) |

Une seule instance de l'application peut tourner (plugin `single-instance`) : deux filtres se feraient concurrence.

## Pour aller plus loin

- [INPUT_ENGINE.md](INPUT_ENGINE.md) : interception, horloge, périmètre, chien de garde, limites.
- [CPS_ALGORITHM.md](CPS_ALGORITHM.md) : règles de décision, exemples, cas limites.
- [SECURITY.md](../security/SECURITY.md) : permissions et surface d'attaque.

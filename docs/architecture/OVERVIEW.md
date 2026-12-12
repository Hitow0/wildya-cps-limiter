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
│       │   ├── components/      # Composants du design system
│       │   ├── features/        # dashboard, clicks, limiter, settings
│       │   ├── services/        # Appels de commandes et abonnements Tauri
│       │   ├── stores/          # État de l'interface (instantanés du moteur, réglages)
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
| `win-input` | Installer le hook, horodater, lire le périmètre, appeler le moteur, publier les décisions. Surveiller le hook. | `cps-engine`, crate `windows` | Toucher au clavier, injecter un événement, bloquer un relâchement |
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

```mermaid
sequenceDiagram
  autonumber
  participant UI as Interface React
  participant Host as Hôte Tauri
  participant Stats as Thread stats
  participant Hook as Thread hook

  UI->>Host: get_state()
  Host-->>UI: État complet (réglages, statut, statistiques)
  UI->>Host: subscribe_snapshots(channel)
  loop 30 fois par seconde au plus
    Stats-->>UI: Instantané (CPS, barres récentes, totaux)
  end
  UI->>Host: set_config({ limit: 17 })
  Host->>Host: Valide et enregistre
  Host->>Hook: Publie la limite (atomique)
  Host-->>UI: Réglages appliqués
  Hook->>Stats: Décisions (file SPSC)
  Note over Hook,Stats: Le hook ne parle jamais à l'interface directement
  Host-->>UI: Événement status (Minecraft détecté, hook rétabli…)
```

| Commande | Effet |
| --- | --- |
| `get_state` | Réglages, statut du moteur, statistiques de session |
| `set_config` | Mode, limite, lissage, debounce, périmètre, boutons ; validés puis publiés |
| `set_enabled` | Active ou désactive le limiteur (installe ou retire le hook) |
| `reset_stats` | Remet les compteurs à zéro ; la fenêtre d'une seconde du moteur est conservée |
| `subscribe_snapshots` | Ouvre le canal d'instantanés à 30 Hz |
| `relaunch_elevated` | Relance l'application en administrateur (cas Minecraft élevé) |

| Événement | Contenu |
| --- | --- |
| `snapshot` | CPS détectés, transmis et bloqués sur 1 s, barres depuis le dernier instantané, totaux |
| `status` | Moteur (actif, en veille, arrêté, dégradé), Minecraft détecté, bandeaux système |

Les types partagés sont définis en Rust et générés pour TypeScript, pour qu'un changement de contrat casse la compilation et pas l'exécution.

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

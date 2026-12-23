# Moteur d'entrée

> Windows : validé en jeu sur la 1.8.9 ([TESTING.md](../development/TESTING.md)). Linux et macOS : testés par la CI seulement, pas encore en jeu ni avec une vraie souris.

Le moteur d'entrée (`crates/mouse-input`) voit chaque clic avant le jeu, demande une décision à `cps-engine` et l'applique. Il ne lit ni n'écrit rien dans Minecraft.

| | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Voir et supprimer un clic | Hook `WH_MOUSE_LL` | Souris prise par evdev, recréée par uinput | `CGEventTap` actif |
| Clic d'un logiciel | `LLMHF_INJECTED` | Souris virtuelle, jamais prise | Processus source non nul |
| Fenêtre au premier plan | `SetWinEventHook`, relue toutes les 100 ms | X11 ou XWayland, toutes les 100 ms | `NSWorkspace` |
| Autorisation | Aucune | Règle udev, mot de passe une fois | Accessibilité |

Le code commun (`filter.rs`, `settings.rs`, `ring.rs`) porte la décision, les réglages atomiques et la file des événements. Un seul thread écoute la souris, quel que soit le système.

## Windows : interception

### Le hook

- `SetWindowsHookExW(WH_MOUSE_LL, …)` installé depuis un thread dédié qui ne fait que pomper ses messages (`GetMessageW`). Windows appelle le callback sur ce thread.
- Le callback reçoit le message (`WM_LBUTTONDOWN`, `WM_LBUTTONUP`, `WM_RBUTTONDOWN`, `WM_RBUTTONUP`, `WM_MOUSEMOVE`, molette…) et une structure `MSLLHOOKSTRUCT`.
- Pour **transmettre**, il appelle `CallNextHookEx` et renvoie son résultat. Pour **supprimer**, il renvoie une valeur non nulle sans appeler la suite : l'événement n'atteint aucune fenêtre.

### Ce qui est examiné

| Événement | Traitement |
| --- | --- |
| Mouvement, molette, boutons latéraux | Transmis aussitôt, sans horodatage ni décision. Une souris à 8 000 Hz envoie des milliers de mouvements par seconde : ce chemin doit rester minimal. |
| Appui d'un bouton filtré | Horodaté, décision du moteur, transmis ou supprimé. |
| Relâchement d'un bouton filtré | Horodaté, toujours transmis (il relance le debounce si son appui a été transmis). |
| Événement marqué `LLMHF_INJECTED` ou `LLMHF_LOWER_IL_INJECTED` | Transmis sans être compté ni filtré, affiché en gris dans le graphe. |
| Bouton non filtré | Transmis. |

Le clavier n'est jamais hooké.

### Flux d'un clic

```mermaid
sequenceDiagram
  autonumber
  participant Souris
  participant Win as Windows
  participant Hook as Callback WH_MOUSE_LL
  participant Eng as cps-engine
  participant Ring as File SPSC
  participant Jeu as Minecraft

  Souris->>Win: Appui gauche
  Win->>Hook: WM_LBUTTONDOWN (MSLLHOOKSTRUCT)
  Hook->>Hook: Horodatage QPC, injecté ?, périmètre ?
  Hook->>Eng: on_press(t)
  alt Transmis
    Eng-->>Hook: Pass
    Hook->>Win: CallNextHookEx
    Win->>Jeu: WM_LBUTTONDOWN
  else Bloqué (limite, rafale, trop proche)
    Eng-->>Hook: Block(raison)
    Hook-->>Win: Valeur non nulle, événement supprimé
  end
  Hook->>Ring: Décision horodatée (quelques octets, sans allocation)
  Souris->>Win: Relâchement gauche
  Win->>Hook: WM_LBUTTONUP
  Hook->>Eng: on_release(t)
  Hook->>Win: CallNextHookEx (toujours)
  Win->>Jeu: WM_LBUTTONUP
```

La raison enregistrée avec chaque décision est celle que le graphe affiche au survol : l'interface ne la recalcule pas.

### Limite : les versions récentes (risque R2)

Minecraft lit ses boutons de souris à partir des messages fenêtre (`WM_*BUTTON*`) via LWJGL 2 (1.7.10, 1.8.9) ou GLFW (versions récentes). Si une version les lisait par Raw Input, supprimer l'événement dans le hook ne l'empêcherait pas d'atteindre le jeu. Tests T1 et T2 : un serveur local compte les coups reçus pendant que le limiteur bloque.

Mesuré par le prototype ([PROTOTYPE.md](../development/PROTOTYPE.md#1-raw-input-nest-pas-filtré-par-le-hook)) : Raw Input voit bien les appuis que le hook supprime. Lunar 1.8.9 lit ses boutons par les messages fenêtre : le blocage fonctionne. Minecraft 26.2 (GLFW 3.5) ne les lit pas ainsi quand le curseur est capturé : le blocage échoue en jeu. D'où le périmètre de la V1 : 1.7.10 et 1.8.9.

## Linux

Sous Linux, aucun logiciel ne peut supprimer un clic déjà livré au bureau, et Wayland n'offre rien pour l'intercepter. Le limiteur passe donc avant le bureau :

1. chaque souris physique est ouverte par evdev (`/dev/input/event*`) et une copie est créée par uinput, avec les mêmes nom, identifiants, boutons et axes, pour que le bureau lui applique les mêmes réglages ;
2. quand la fenêtre au premier plan est dans le périmètre, la vraie souris est prise (`EVIOCGRAB`) : le bureau ne la voit plus ;
3. chaque trame lue est réémise aussitôt par la copie, dans l'ordre, sans les appuis retirés ;
4. hors du périmètre, la vraie souris est rendue et parle directement au bureau.

Rien n'est ajouté ni gardé pour plus tard : la copie ne répète que des événements reçus de la main du joueur.

- **Prise et reprise sans bouton enfoncé.** La souris n'est prise ou rendue que si aucun bouton n'est appuyé, pour ne perdre aucun relâchement. Une nouvelle copie a 700 ms pour être adoptée par le bureau avant la première prise.
- **Souris virtuelles.** Un clic fabriqué par un logiciel vient d'une souris créée sous `/sys/devices/virtual` ou du serveur graphique : elle n'est pas prise, ses clics passent sans être vus, donc absents du graphe.
- **Claviers et pavés tactiles.** Un périphérique avec la touche A ou sans axes relatifs n'est pas une souris : il n'est jamais pris.
- **Souris branchée en jeu.** La liste est relue toutes les 2 s.
- **Souris déjà prise par un autre logiciel.** Elle continue de marcher sans filtre, et l'application affiche une erreur.
- **Événements perdus** (`SYN_DROPPED`). La copie relâche tout bouton qui n'est plus enfoncé.
- **Arrêt ou plantage.** Le noyau ferme les descripteurs : la vraie souris revient au bureau et la copie disparaît.

**Premier plan.** Lu par `_NET_ACTIVE_WINDOW` sur le serveur X11, toutes les 100 ms. Sous Wayland, Minecraft 1.8.9 passe par XWayland, qui répond aussi. Une fenêtre purement Wayland apparaît comme « aucune » : pour un jeu dans ce cas, le périmètre « Partout » reste disponible.

**Autorisation.** Lire une souris et créer une copie demandent des droits. Une [règle udev](../../crates/mouse-input/linux/70-wildya-cps-limiter.rules) les donne à l'utilisateur assis devant l'ordinateur, pour les souris et uinput seulement. Le paquet `.deb` l'installe ; sinon, « Autoriser » l'installe par `pkexec`, une seule fois. L'application ne tourne jamais en root.

## macOS

Un `CGEventTap` de session, actif, reçoit les appuis et relâchements gauches et droits. macOS attend la réponse avant de livrer le clic : garder ou supprimer, comme sous Windows. Le clavier n'est pas demandé.

- **Clic d'un logiciel.** Son processus source (`EVENT_SOURCE_UNIX_PROCESS_ID`) n'est pas nul : il passe sans être compté.
- **Tap désactivé par macOS** (réponse trop lente). Il est relancé et l'application le signale.
- **Autorisation.** Réglages Système, Confidentialité et sécurité, Accessibilité. Retirée en cours de route, le tap est rendu aussitôt, puis repris quand elle revient. L'application est signée « ad hoc », sans identité stable : après une mise à jour, macOS peut redemander l'autorisation.

Les versions 1.13 et plus ne sont pas signalées à part sous Linux et macOS : le clic y est retiré avant d'atteindre le jeu, quelle que soit la façon dont il lit la souris. Le comportement en jeu reste à tester.

## Reconnaître Minecraft sous Linux et macOS

La fenêtre au premier plan est celle d'un Minecraft si son processus est un Java dont la ligne de commande ou, sous Linux, la classe ou le titre de la fenêtre nomme le jeu ou un client connu (`unix.rs`). La ligne de commande est comparée à ces mots puis oubliée. Sous macOS, le titre des fenêtres n'est pas lu : le système demanderait l'autorisation d'enregistrer l'écran, et la version du jeu n'est donc pas affichée.

## Horloge

| Source | Résolution | Usage |
| --- | --- | --- |
| `QueryPerformanceCounter` (Windows) | Inférieure à la microseconde | Toutes les décisions, fenêtres et intervalles |
| `CLOCK_BOOTTIME` (Linux), `CLOCK_MONOTONIC_RAW` (macOS) | Nanoseconde | Idem ; elles avancent pendant la veille, sans remise à zéro au réveil |

L'horodatage est pris à l'entrée du callback. L'horloge est monotone : un changement d'heure système ne fausse rien. `cps-engine` ne lit jamais l'horloge lui-même ; il reçoit l'instant en paramètre, ce qui rend ses tests déterministes.

Après une sortie de veille de Windows (`PBT_APMRESUMEAUTOMATIC` ou `PBT_APMRESUMESUSPEND`, reçus par `PowerRegisterSuspendResumeNotification`), le thread du hook remet l'état du moteur à zéro. Si Windows refuse l'abonnement, le limiteur filtre quand même, sans cette remise à zéro, et la santé de l'entrée le signale.

## Périmètre

Cette section décrit Windows ; Linux et macOS suivent les mêmes règles avec leurs propres sources. Avec le périmètre « Minecraft », un hook d'événements `SetWinEventHook(EVENT_SYSTEM_FOREGROUND, …, WINEVENT_OUTOFCONTEXT)` prévient de chaque changement de fenêtre au premier plan. L'événement ne sert que de signal : la fenêtre lue est celle que donne `GetForegroundWindow`. Un clic sur une fenêtre sans activation (`WS_EX_NOACTIVATE`, comme certains overlays) envoie en effet cet événement sans que le premier plan change ; croire l'événement mettait le limiteur en veille par-dessus Minecraft jusqu'au prochain changement de fenêtre. Trouvé et gardé par le test d'intégration des clics injectés. L'événement peut aussi arriver trop tôt : au lancement de Lunar 1.8.9, Windows annonce la fenêtre du jeu alors que `GetForegroundWindow` donne encore l'ancienne, puis passe le jeu au premier plan deux secondes plus tard sans nouvel événement. Le jeu restait non détecté, donc non filtré, jusqu'au premier Alt+Tab (trouvé en jeu, WCL-035). Le thread relit donc aussi le premier plan toutes les 100 ms et réévalue dès que la fenêtre a changé ; un changement manqué est rattrapé en 100 ms au plus, gardé par le test `a_missed_foreground_change_is_caught_by_the_poll`. À chaque changement :

1. lecture de la classe de fenêtre : `LWJGL` (1.7.10, 1.8.9) est filtrée ; `GLFW30` (1.13 et plus) est reconnue mais signalée comme version non prise en charge, sans filtrage ;
2. lecture du processus propriétaire (`javaw.exe` pour Lunar) et de son élévation, pour l'affichage et pour le cas d'un jeu lancé en administrateur ; pour une fenêtre de jeu, lecture du titre pour en tirer la version affichée (« Minecraft 1.8.9 », « Lunar Client 1.8.9 … ») — la version d'un launcher (« v2.15.1 ») est ignorée, et le titre d'une autre fenêtre n'est pas gardé. `GetWindowTextW` lit le titre d'une fenêtre d'un autre processus sans lui envoyer de message : un jeu figé ne bloque pas ce thread ;
3. mise à jour d'un booléen atomique lu par le hook.

Avec le périmètre « Partout », tout est filtré sauf les fenêtres du limiteur lui-même (processus courant) : ses boutons répondent toujours, et sa zone d'essai voit chaque appui. Elle les fait décider par sa propre instance du moteur, avec les mêmes réglages, sans rien compter dans les CPS. Ses instants viennent de la fenêtre (`event.timeStamp`, au dixième de milliseconde, après le passage par la file de messages) et non du hook : la zone d'essai montre le comportement des réglages, pas une mesure à la microseconde.

Le jeu est reconnu par sa classe de fenêtre, pas par son exécutable : un client peut renommer son `javaw.exe`. Les classes reconnues sont passées au démarrage de l'entrée (`ScopeRules`) ; l'hôte pourra les lire dans un fichier de réglages pour en ajouter sans recompiler. Le hook ne fait aucun appel système pour savoir s'il est dans le jeu. Aucune injection, aucune lecture de la mémoire ou des fichiers du jeu.

## Windows : budget de temps et chien de garde

Windows retire sans prévenir un hook dont le callback dépasse `LowLevelHooksTimeout` (au plus 1 s depuis Windows 10 1709). La souris n'est alors plus filtrée (risque R1).

Mesuré par le prototype sur Windows 11 26H2 ([PROTOTYPE.md](../development/PROTOTYPE.md#2-un-callback-trop-lent-laisse-passer-lappui)) : Windows n'attend le callback qu'environ 310 ms, puis livre l'événement quelle que soit la décision ; le hook n'a pas été retiré en 30 callbacks lents. Le premier effet d'un hook lent est donc une fuite d'appuis. Le thread du hook tourne en priorité haute, et chaque appel de plus de 200 ms est compté comme décision possiblement ignorée.

- **Budget** : 50 µs par appel, cible p99 sous 1 ms mesurée en T3. Décision en temps constant, tampons préalloués, aucune allocation, aucun verrou, aucune E/S.
- **Chien de garde** : une fenêtre message-only reçoit les appuis en Raw Input (`RIDEV_INPUTSINK`), en lecture seule. Si Raw Input voit des appuis et que le hook n'en voit plus depuis 500 ms, le hook est réinstallé, le moteur passe en état dégradé le temps de la réinstallation, et le joueur est prévenu (bandeau et notification). Deux réinstallations sont séparées d'au moins 2 s. Rien n'est fait quand la fenêtre au premier plan est élevée et le limiteur non (section suivante) : Windows y cache les clics au hook, réinstaller n'y changerait rien et tournerait en boucle. Test T4.

## Windows : Minecraft lancé en administrateur

Un processus non élevé ne reçoit pas les événements destinés à une fenêtre élevée (UIPI). Si le jeu au premier plan est élevé et que le limiteur ne l'est pas, le statut porte `gameOutOfReach`, un bandeau le dit et propose de relancer le limiteur en administrateur. Un jeton illisible compte comme élevé : c'est le cas habituel d'un processus élevé vu d'un processus qui ne l'est pas. Seules les fenêtres de jeu sont concernées.

L'alerte reste tant que ce jeu tourne, même quand une autre fenêtre passe au premier plan : le joueur doit pouvoir aller sur le limiteur et cliquer « Relancer en administrateur ». Liée au seul premier plan, elle disparaissait à ce moment-là (trouvé en jeu, WCL-035). Le processus du jeu est suivi par un handle `PROCESS_QUERY_LIMITED_INFORMATION`, que Windows accorde sur un processus élevé, et `GetExitCodeProcess`. Sa fin efface l'alerte, comme un jeu à portée revenu au premier plan. Test T5 : avec Lunar 1.8.9 lancé en administrateur, le hook ne voit aucun clic du jeu (16 CPS en jeu, aucun appui enregistré), le statut le signale.

## Appui bloqué, relâchement transmis

Supprimer un appui puis transmettre son relâchement envoie au jeu un relâchement sans appui. Aucun effet n'est attendu dans Minecraft (risque R9), à vérifier en T6 : attaque, utilisation d'objet, glisser dans l'inventaire. L'inverse (bloquer un relâchement) est interdit : il peut laisser un bouton enfoncé.

## Debounce et appui maintenu

Le debounce ne supprime que des appuis. Si la souris rebondit à l'appui (appui, relâchement, appui en quelques millisecondes), le second appui est supprimé mais le relâchement intermédiaire a été transmis : le jeu voit un clic très court, puis plus rien alors que le joueur maintient le bouton. Un minage ou un arc peut se couper (risque R10). Smart CPS, le mode par défaut, n'a pas ce problème : il ne retire rien sous la limite.

## Arrêt propre

Désactiver le limiteur ou quitter l'application rend la souris au système : hook retiré sous Windows, souris rendue sous Linux, tap détruit sous macOS. Comme aucun relâchement n'a jamais été bloqué, aucun bouton ne reste enfoncé. Un plantage a le même effet : le système libère lui-même ce que le processus tenait.

## Limites connues

- Windows : un jeu ou un client qui lirait les boutons par Raw Input échapperait au filtrage (R2).
- Linux : Minecraft n'est reconnu que par X11 ou XWayland.
- L'ordre d'appel entre plusieurs hooks bas niveau (logiciels de souris, overlays, macros) n'est pas maîtrisé (R8, test T8).
- Les clics injectés par un autre logiciel ne sont pas filtrés, par choix (D4).
- Le serveur compte les paquets qu'il reçoit ; la gigue réseau ou un ralentissement du client peut regrouper des appuis (R5). La marge par défaut (18 sur 20) couvre ce cas.
- Session Bureau à distance, machine virtuelle : hors matrice de test V1.

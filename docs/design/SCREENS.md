# Écrans

Captures de la maquette validée le 12 décembre 2026. La fenêtre fait 1240 × 800 par défaut ; la barre latérale mène aux trois pages, Paramètres s'ouvre en modale.

```mermaid
flowchart LR
  Tray["Zone de notification"] -->|Ouvrir| Dash["Tableau de bord"]
  Dash -->|Voir le détail| Clics["Clics"]
  Dash -->|Changer de périmètre| Lim["Limiteur"]
  Dash <--> Clics
  Clics <--> Lim
  Dash -->|Paramètres| Set["Paramètres (modale)"]
  Clics --> Set
  Lim --> Set
  Dash -->|Fermer la fenêtre| Tray
```

## Tableau de bord

![Tableau de bord pendant une limitation](../images/dashboard.png)

L'écran d'ouverture. Il répond en un coup d'œil à « suis-je protégé, et combien je clique ? ».

- **CPS actuel** sur une seconde glissante : détectés en grand, transmis et bloqués à côté, jauge avec ta limite et la limite serveur (20).
- **État** : Minecraft détecté ou non, limiteur, moteur, périmètre.
- **Mode** et **Limite CPS** modifiables sans quitter l'écran ; effet immédiat.
- **Session** : totaux, part filtrée, fluidité sur 10 s, bouton de réinitialisation.
- **Clics en direct** sur 6 s ; survoler une barre fige l'affichage et donne l'heure, l'écart et la raison.

### États

| État | Capture | Ce qui change |
| --- | --- | --- |
| Actif, sous la limite | ![Actif](../images/dashboard-actif.png) | Pastille « Sous la limite », aucune barre rouge. |
| Limitation | ![Limitation](../images/dashboard.png) | Carte CPS bordée de rouge, pastille « Limitation en cours ». |
| En veille | ![En veille](../images/dashboard-veille.png) | Minecraft absent du premier plan : rien n'est filtré ni enregistré, la carte explique pourquoi. |
| No Debounce | ![No Debounce](../images/dashboard-no-debounce.png) | Pastille orange « Aucun filtrage », rouge si plus de 20 CPS transmis. |
| Désactivé | — | Compteurs en tiret, bouton « Activer ». |

## Clics

![Visualisation des clics](../images/clics.png)

La page de détail. Elle sert à comprendre ses rafales et à régler le limiteur.

- Indicateurs : détectés, transmis, bloqués, fluidité, régularité, pic de session.
- **Timeline** sur 5, 10 ou 20 s, avec pause. Infobulle au survol : numéro du clic, heure, écart, raison détaillée (« Limite atteinte », « Lissage : même tick probable », « Debounce : rebond probable »).
- **Histogramme** des 30 dernières secondes, transmis et bloqués empilés, avec ta limite et la limite serveur.
- **Journal** des derniers appuis, filtrable sur les bloqués.

## Limiteur

![Configuration du limiteur](../images/limiteur.png)

- **Activation et mode** : interrupteur général, Smart CPS Limiter ou No Debounce (avertissement orange dans ce cas).
- **Limite CPS** : 1 à 20, boutons et curseur, raccourci vers la valeur recommandée (18), marge sous le serveur affichée.
- **Lissage** : Désactivé, Standard, Fort, avec une phrase qui dit ce que fait chaque option.
- **Debounce** : 0 à 10 ms, nombre de rebonds ignorés sur 30 s, phrase d'aide qui prévient qu'une valeur trop haute coupe des appuis butterfly.
- **Zone d'essai** : cliquer dans le cadre applique les mêmes réglages qu'en jeu, hors statistiques de session.
- **Périmètre et boutons** : Minecraft uniquement ou global, clic gauche et clic droit.

En No Debounce, la carte de limite est atténuée et ses contrôles désactivés.

## Paramètres

![Paramètres, onglet Général](../images/parametres.png)

Modale à quatre onglets :

| Onglet | Contenu |
| --- | --- |
| Général | Démarrage avec Windows, réduction dans la zone de notification, lancement minimisé, thème, langue |
| Comportement | Filtrage au lancement, mode, limite et périmètre par défaut |
| Statistiques | Affichage des clics bloqués, durée conservée, remise à zéro ; les compteurs ne vivent qu'en mémoire et repartent de zéro à chaque lancement |
| À propos | Version, build, éditeur, signature vérifiée par Windows, site, licence ; le dépôt quand il sera public (Q8) |

![Paramètres, onglet À propos](../images/parametres-a-propos.png)

## Zone de notification

![Icône, menu et notifications](../images/zone-de-notification.png)

- L'icône change selon l'état ; l'infobulle donne l'état et les CPS.
- Menu natif Windows : CPS actuel, Ouvrir, Limiteur activé, Changer de mode, Quitter.
- Notification unique à la première fermeture de la fenêtre (« Toujours actif en arrière-plan ») et notification si Windows a retiré le hook puis qu'il a été réinstallé.

## Thème clair

| Tableau de bord | Limiteur |
| --- | --- |
| ![Tableau de bord clair](../images/dashboard-clair.png) | ![Limiteur clair](../images/limiteur-clair.png) |

Même structure, contrastes recalculés (voir [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md#accessibilité)).

## Parcours utilisateur

### Premier lancement

1. Le joueur installe l'application et la lance.
2. Tableau de bord : Smart CPS Limiter actif à 18, périmètre Minecraft, état « En veille ».
3. Il lance Minecraft : l'état passe à « Sous la limite » dès que le jeu est au premier plan.
4. Il ferme la fenêtre : une notification unique lui dit que le limiteur reste actif dans la zone de notification.

### Régler sa limite

1. Page Limiteur, il teste ses clics dans la zone d'essai.
2. Il change la limite ou le lissage ; l'effet est immédiat, y compris dans la zone d'essai.
3. Si sa souris double-clique toute seule, il monte le debounce de quelques millisecondes et regarde le compteur de rebonds.

### Comprendre un blocage

1. Pastille « Limitation en cours » sur le tableau de bord.
2. Il survole une barre rouge : la raison s'affiche.
3. « Voir le détail » ouvre la page Clics pour les 20 dernières secondes et le journal.

## Interactions communes

- Survoler une timeline fige son affichage ; le moteur, lui, continue.
- Toute modification de réglage déclenche un toast court qui confirme ce qui a changé.
- Les actions risquées (No Debounce, désactivation) le disent dans leur toast et leur couleur, sans boîte de confirmation : le joueur doit pouvoir changer en pleine partie.

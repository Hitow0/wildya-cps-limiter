# Écrans

Captures de l'application avec des clics simulés. La maquette, planches et prototype cliquable, montre les mêmes écrans. La fenêtre fait 440 × 620, 400 × 560 au minimum. Une page, une page de paramètres, rien d'autre.

```mermaid
flowchart LR
  Tray["Zone de notification"] -->|Ouvrir| Main["Page principale"]
  Main <-->|engrenage · retour| Set["Paramètres"]
  Main -->|Fermer la fenêtre| Tray
```

## Page principale

![Page principale pendant une limitation](../images/limitation.png)

De haut en bas :

- **Statut** : une phrase qui dit ce que fait le limiteur, et son interrupteur.
- **CPS** : le nombre que le jeu reçoit, en grand. Dessous, ce que le joueur a cliqué et ce qui a été retiré.
- **Graphe** : une barre par clic des 4 dernières secondes. Haute et bleue : transmis. Courte, rouge et hachurée : retiré. Grise : clic d'un logiciel. Survolé, il se fige et dit pourquoi un clic a été retiré. Cliquer dedans essaie les réglages, sans lancer le jeu.
- **Mode** : Smart CPS ou Debounce, et le seul réglage qui lui sert.

### États

| Sous la limite | Debounce | En attente |
| --- | --- | --- |
| ![Rien n'est retiré](../images/sous-la-limite.png) | ![Mode Debounce](../images/debounce.png) | ![En attente de Minecraft](../images/en-attente.png) |

| État | Ce qui change |
| --- | --- |
| Actif | « Actif sur Minecraft 1.8.9 », point bleu. |
| En attente de Minecraft | Rien n'est filtré ni compté. |
| Désactivé | Interrupteur coupé. |
| Limite à 19 ou 20 | Texte orange : l'épée peut marquer un arrêt à très haute cadence. |
| Debounce, plus de 20 CPS transmis | Nombre en rouge, texte orange : le serveur peut sanctionner. |
| Version récente sous Windows | « Minecraft 1.21 n'est pas filtrée ». |

### Bandeaux

![Autorisation demandée sous Linux](../images/autorisation.png)

Un seul à la fois, au-dessus du statut, avec le bouton qui règle le problème. Du plus grave au moins grave : action impossible, souris non filtrée, autorisation à donner (Linux, macOS), Minecraft en administrateur (Windows), mise à jour.

## Paramètres

![Paramètres](../images/parametres.png)

Une seule page : où filtrer (Minecraft ou partout), quels boutons, lancement et fermeture, mises à jour, thème. En bas : version, signature, notes de version et site.

## Zone de notification

![Icône, menu et notifications](../images/zone-de-notification.png)

- L'icône change selon l'état ; l'infobulle donne les CPS et le mode.
- Menu du système : CPS actuel, Ouvrir, Limiteur activé, Changer de mode, Quitter.
- Notification quand le système a coupé l'écoute de la souris, si la fenêtre n'est pas devant.

## Thème clair

![Page principale, thème clair](../images/clair.png)

Même structure, contrastes recalculés ([DESIGN_SYSTEM.md](DESIGN_SYSTEM.md#accessibilité)).

## Parcours

### Premier lancement

1. Le joueur installe l'application et la lance. Sous Linux et macOS, un bandeau lui demande l'autorisation de filtrer la souris.
2. Smart CPS est actif à 18, « En attente de Minecraft ».
3. Il lance le jeu : « Actif sur Minecraft 1.8.9 ».
4. Il ferme la fenêtre : le limiteur continue dans la zone de notification.

### Choisir son mode

- **Trop de CPS** : Smart CPS, limite de 10 à 20.
- **Souris qui double-clique, ou envie de régler son écart** : Debounce, de 0 à 20 ms.

Il essaie en cliquant dans le graphe. L'effet est immédiat, y compris en pleine partie, et les réglages sont retrouvés au prochain lancement.

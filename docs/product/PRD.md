# PRD · Wildya CPS Limiter

| Champ | Valeur |
| --- | --- |
| Produit | Wildya CPS Limiter |
| Éditeur | Wildya Network |
| Plateformes | Windows 10 et 11, Linux, macOS 11 et plus |
| Statut | Maquette et ADR validées le 12 décembre 2026 ; modes, interface et plateformes révisés le 22 décembre 2026 |
| Décisions techniques | [ADR-001](../adr/ADR-001.md) |

## Vision

Un joueur qui clique vite doit pouvoir jouer sur Wildya Network sans craindre une sanction automatique pour dépassement de CPS. L'outil le protège de façon transparente : il supprime ce qui dépasse, n'ajoute rien, ne retarde rien et montre tout.

Il doit être fiable, léger, compréhensible en un coup d'œil, fidèle à l'identité visuelle de Wildya et rassurant pour un joueur comme pour un antivirus.

## Objectifs

1. Régler les CPS trop élevés, et rien d'autre : sous sa limite, le joueur garde tous ses clics.
2. Ne jamais arrêter l'épée : aucun coup annulé à cause du logiciel.
3. Ne jamais laisser un bouton enfoncé, ne jamais retarder ni fabriquer un clic.
4. Montrer en temps réel ce qui passe et ce qui est retiré, et pourquoi, sur un seul écran.
5. Fonctionner sans toucher au jeu : ni injection, ni lecture de mémoire, ni driver.

## Utilisateurs cibles

| Profil | Besoin | Ce qu'il regarde |
| --- | --- | --- |
| Butterfly clicker | Garder son style sans risquer de sanction | Ses CPS transmis |
| Joueur dont la souris double-clique | Régler son propre debounce | L'écart choisi et les clics retirés |
| Staff Wildya | Recommander un outil fiable en ticket | Le nom, la source, la signature |

## Fonctionnalités

### Modes

Deux modes distincts : le joueur utilise l'un **ou** l'autre.

**Smart CPS** (par défaut) : limite de 10 à 20 CPS, 18 recommandé. Rien n'est retiré tant que le joueur ne dépasse pas sa limite. Au-dessus, les clics en trop sont retirés sans jamais arrêter l'épée. Sous 10 CPS, une limite est inutile : elle n'est pas proposée.

**Debounce** : écart minimal de 0 à 20 ms entre deux clics. Ne plafonne pas les CPS, et le dit. À 0 ms, rien n'est filtré.

Changement instantané, même en pleine partie. Chaque clic retiré garde sa raison.

### Périmètre

- **Minecraft** (par défaut) : filtrage actif quand Minecraft est au premier plan, détecté sans injection.
- **Partout** : filtrage dans toutes les fenêtres.
- Clic gauche filtré par défaut ; clic droit en option.
- Architecture prête pour des profils par application (hors V1).

### Visualisation

- CPS transmis en grand ; cliqués et retirés dessous.
- Graphe compact des 4 dernières secondes : bleu transmis, rouge hachuré retiré, gris clic d'un logiciel. Raison au survol.
- Cliquer dans le graphe essaie les réglages sans lancer le jeu.

### Fonctionnement en arrière-plan

- Icône dans la zone de notification, dont l'aspect suit l'état (actif, limitation, en veille, désactivé).
- Menu : CPS actuel, Ouvrir, Activer ou désactiver, Changer de mode, Quitter.
- Fermer la fenêtre garde le limiteur actif ; Quitter désactive proprement le moteur et rend la souris au système.

### Paramètres

Une page : périmètre, boutons filtrés, lancement au démarrage, fenêtre au lancement et à la fermeture, mises à jour, thème, version et signature. Tous les réglages sont retrouvés au lancement suivant.

## Règles fonctionnelles

| Id | Règle |
| --- | --- |
| RF1 | Un appui est transmis immédiatement ou supprimé. Aucune file d'attente, aucun délai volontaire. Sous Linux, l'événement réel est réémis aussitôt par une copie de la souris. |
| RF2 | L'application n'ajoute jamais de clic. |
| RF3 | Un relâchement est toujours transmis, que son appui ait été transmis ou bloqué. |
| RF4 | Smart CPS : aucun clic n'est retiré tant que le joueur n'a pas cliqué plus que sa limite sur la dernière seconde. Au-dessus, un clic passe toujours si le dernier transmis date de 200 ms ou plus ; les clics transmis ne dépassent jamais 20 par seconde. |
| RF5 | Un appui injecté par un logiciel n'est ni compté ni filtré ; il est affiché en gris et signalé. |
| RF6 | Le clavier n'est jamais observé ni bloqué. |
| RF7 | Désactiver le limiteur ou quitter l'application rend la souris au système. |
| RF8 | Les clics restent en mémoire ; rien n'est envoyé hors du PC. |
| RF9 | Avec le périmètre Minecraft, rien n'est filtré ni enregistré hors du jeu. |
| RF10 | Tout réglage s'applique immédiatement, sans redémarrage. |

## Critères d'acceptation V1

- Aucun clic retiré sous la limite, et jamais plus de 20 transmis sur une seconde, vérifié par les tests du moteur.
- Aucun trou de 300 ms ou plus dû au limiteur, de 10 à 18 CPS de limite, vérifié par les tests du moteur.
- Aucun bouton resté enfoncé, sur toutes les séquences de test (combat, objet, inventaire, changement de mode en combat).
- Temps passé dans le hook sous 1 ms au 99e centile.
- Processeur sous 1 % et mémoire sous 40 Mo fenêtre fermée.
- Blocage effectif confirmé sur Minecraft 1.8.9 et sur une version récente (T1, T2).
- La souris retrouve un fonctionnement normal après arrêt.
- Binaires signés, sommes SHA-256 publiées, documentation utilisateur à jour.

Ces cibles sont à mesurer : aucune n'est considérée comme atteinte sans mesure.

## Hors périmètre V1

- Driver noyau, injection dans le jeu, lecture de sa mémoire.
- Profils par application (architecture prévue, interface absente).
- Télémétrie et statistiques envoyées au serveur.

## Questions ouvertes

Les questions Q1 à Q8 (étalement au-dessus de la limite, règle de comptage du serveur, versions supportées, clic droit, licence, langues, signature, canal de téléchargement) sont suivies dans l'[ADR-001](../adr/ADR-001.md#questions-encore-ouvertes).

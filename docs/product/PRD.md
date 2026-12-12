# PRD · Wildya CPS Limiter

| Champ | Valeur |
| --- | --- |
| Produit | Wildya CPS Limiter |
| Éditeur | Wildya Network |
| Plateforme | Windows 10 et 11, x64 |
| Statut | Maquette et ADR validées le 12 décembre 2026 |
| Décisions techniques | [ADR-001](../adr/ADR-001.md) |

## Vision

Un joueur qui clique vite doit pouvoir jouer sur Wildya Network sans craindre une sanction automatique pour dépassement de CPS. L'outil le protège de façon transparente : il supprime ce qui dépasse, n'ajoute rien, ne retarde rien et montre tout.

Il doit être fiable, léger, compréhensible en un coup d'œil, fidèle à l'identité visuelle de Wildya et rassurant pour un joueur comme pour un antivirus.

## Objectifs

1. Garder les clics transmis sous la limite choisie, sur toute fenêtre d'une seconde.
2. Préserver la fluidité du combat : le moins de longs trous possible entre deux clics transmis.
3. Ne jamais laisser un bouton enfoncé, ne jamais retarder ni fabriquer un clic.
4. Montrer en temps réel ce qui est détecté, transmis et bloqué, et pourquoi.
5. Fonctionner sans toucher au jeu : ni injection, ni lecture de mémoire, ni driver.

## Utilisateurs cibles

| Profil | Besoin | Ce qu'il regarde |
| --- | --- | --- |
| Butterfly clicker | Garder son style sans risquer de sanction | Ses CPS transmis |
| Joueur curieux | Voir ses statistiques et sa régularité, souvent en No Debounce | La timeline et les statistiques |
| Staff Wildya | Recommander un outil fiable en ticket | Le nom, la source, la signature |

## Fonctionnalités

### Modes

**Smart CPS Limiter** (par défaut) : limite de 1 à 20 CPS, 18 recommandé. Activation et changement instantanés, même en pleine partie.

**No Debounce** : aucun filtrage logiciel. Tous les appuis passent, les statistiques restent visibles. L'interface prévient que le joueur n'est plus protégé. Ce mode ne prétend pas supprimer le debounce matériel ou le comportement du firmware de la souris.

### Limitation

- Plafond calculé sur une seconde glissante (soit 20 ticks du jeu), à partir d'horodatages haute précision.
- **Lissage** : Désactivé, Standard ou Fort. Pensé pour les ticks de 50 ms : il évite de dépenser la limite sur deux clics du même tick et répartit les clics transmis sans long trou.
- **Debounce** : 0 à 10 ms, 0 par défaut. Ignore un appui trop proche du dernier front du même bouton, comme le réglage des souris.
- L'application distingue les clics physiques détectés, les clics transmis et les clics bloqués, avec la raison de chaque blocage.

### Périmètre

- **Minecraft uniquement** (par défaut) : filtrage actif quand Minecraft est au premier plan, détecté sans injection.
- **Global** : filtrage partout.
- Clic gauche limité par défaut ; clic droit en option.
- Architecture prête pour des profils par application (hors V1).

### Visualisation

- CPS en direct : détectés, transmis, bloqués, jauge avec la limite et la limite serveur.
- Timeline des clics : bleu transmis, rouge bloqué, gris ignoré (clic injecté par un logiciel). Survol : heure, écart, raison.
- Histogramme sur 30 s, journal filtrable, totaux de session.
- Indicateur de fluidité (part des ticks où le joueur a cliqué qui ont reçu un clic transmis) et de régularité (écart-type des intervalles).
- Zone d'essai pour tester ses réglages sans lancer le jeu.

### Fonctionnement en arrière-plan

- Icône dans la zone de notification, dont l'aspect suit l'état (actif, limitation, No Debounce, en veille, désactivé).
- Menu : CPS actuel, Ouvrir, Activer ou désactiver, Changer de mode, Quitter.
- Fermer la fenêtre garde le limiteur actif ; Quitter désactive proprement le moteur et rend la souris à Windows.

### Paramètres

Général (démarrage avec Windows, réduction dans la zone de notification, lancement minimisé, thème, langue), Comportement (mode, limite et périmètre par défaut), Statistiques (réinitialisation, clics bloqués affichés, durée conservée), À propos (version, signature, site, dépôt, licence).

## Règles fonctionnelles

| Id | Règle |
| --- | --- |
| RF1 | Un appui est transmis immédiatement ou supprimé. Aucune file d'attente, aucun rejeu, aucun délai ajouté. |
| RF2 | L'application ne génère jamais de clic synthétique. |
| RF3 | Un relâchement est toujours transmis, que son appui ait été transmis ou bloqué. |
| RF4 | Sur toute fenêtre glissante d'une seconde, le nombre d'appuis transmis ne dépasse pas la limite. |
| RF5 | Un appui injecté par un logiciel n'est ni compté ni filtré ; il est affiché en gris et signalé. |
| RF6 | Le clavier n'est jamais observé ni bloqué. |
| RF7 | Désactiver le limiteur ou quitter l'application retire le hook et rend la souris à Windows. |
| RF8 | Les statistiques restent en mémoire ; rien n'est envoyé hors du PC. |
| RF9 | En mode Minecraft uniquement, rien n'est filtré ni enregistré hors du jeu. |
| RF10 | Tout réglage s'applique immédiatement, sans redémarrage. |

## Critères d'acceptation V1

- Aucun appui transmis au-delà de la limite sur toute fenêtre d'une seconde, mesuré sur le banc de test.
- Aucun bouton resté enfoncé, sur toutes les séquences de test (combat, objet, inventaire, changement de mode en combat).
- Temps passé dans le hook sous 1 ms au 99e centile.
- Processeur sous 1 % et mémoire sous 40 Mo fenêtre fermée.
- Blocage effectif confirmé sur Minecraft 1.8.9 et sur une version récente (T1, T2).
- La souris retrouve un fonctionnement normal après arrêt.
- Binaires signés, sommes SHA-256 publiées, documentation utilisateur à jour.

Ces cibles sont à mesurer : aucune n'est considérée comme atteinte sans mesure.

## Hors périmètre V1

- macOS et Linux.
- Driver noyau, injection dans le jeu, lecture de sa mémoire.
- Profils par application (architecture prévue, interface absente).
- Télémétrie et statistiques envoyées au serveur.

## Questions ouvertes

Les questions Q1 à Q8 (lissage par défaut, règle de comptage du serveur, versions supportées, clic droit, licence, langues, signature, canal de téléchargement) sont suivies dans l'[ADR-001](../adr/ADR-001.md#questions-encore-ouvertes).

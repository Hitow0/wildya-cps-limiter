# Design system

Dérivé de la charte de la refonte du site Wildya. La référence visuelle est la maquette validée (planches « Charte » et « Composants ») ; ce document en est la version texte pour le développement. Les noms de jetons sont ceux des variables CSS de l'application.

## Ce qui vient du site, ce qui change

Repris du site :

- Fonds Abyss et textes au même hex que le site.
- Wildya Blue `#0068FF` réservé aux aplats ; texte blanc dessus à 4,75:1.
- Liens et valeurs bleues en `#3D8BFF`, survol `#85B6FC`.
- Unbounded 700–800 jamais sous 18 px ; Inter pour l'interface ; JetBrains Mono pour les données.
- Mint pour ce qui va bien, rouge pour ce qui bloque, orange pour ce qui alerte.

Adapté à une application de bureau :

- Texte courant à 13–14 px : la fenêtre fait 440 × 620 et tout doit tenir sans défilement.
- Unbounded sert aussi au gros chiffre CPS (76 px), seule valeur lue en jeu du coin de l'œil.
- Trois couleurs sémantiques figées pour les clics (transmis, retiré, ignoré) ; rien d'autre ne les utilise.
- Les couleurs Gold et Discord du site ne sont pas utilisées.
- Cartes à plat, bordure 1 px, aucune ombre ; pas de halo ni de soulèvement au survol.
- Thème clair complet, même structure, contrastes recalculés.

## Couleurs

### Thème sombre (par défaut)

| Jeton | Valeur | Usage |
| --- | --- | --- |
| `--bg` | `#070A12` | Fond de fenêtre |
| `--deep` | `#05070D` | Barre de titre |
| `--side` | `#0A0E18` | Fond secondaire |
| `--card` | `#0C111D` | Cartes |
| `--raise` | `#121A2B` | Survol, élément actif |
| `--line` | `#1A2438` | Bordures de carte |
| `--line2` | `#26314D` | Bordures fortes, rail |
| `--ov` | `rgba(3,5,10,.66)` | Voile |
| `--tx` | `#F2F5FF` | Titres, valeurs |
| `--tx1` | `#D6DDF0` | Libellés forts |
| `--tx2` | `#A9B4CF` | Texte courant |
| `--mut` | `#7C88A6` | Légendes, axes |
| `--off` | `#3A4560` | Désactivé |
| `--bt` | `#3D8BFF` | Liens, valeur transmise |
| `--tipbg` / `--tiptx` | `#F2F5FF` / `#0B1020` | Infobulle inversée |
| `--blue` | `#0068FF` | Aplats : boutons, switch |
| `--blueh` | `#2A7BFF` | Survol primaire |
| `--ok` | `#3D8BFF` | Barre transmise |
| `--blk` | `#FF4D5E` | Barre bloquée |
| `--blkt` | `#FF8A96` | Texte bloqué |
| `--warn` | `#FF9A3D` | Alerte |
| `--mint` | `#2EE6A6` | OK |
| `--ign` | `#56627E` | Barre ignorée |

### Thème clair

| Jeton | Valeur | Usage |
| --- | --- | --- |
| `--bg` | `#F4F6FB` | Fond de fenêtre |
| `--deep` | `#E6EBF3` | Barre de titre |
| `--side` | `#ECF0F7` | Fond secondaire |
| `--card` | `#FFFFFF` | Cartes |
| `--raise` | `#E9EEF6` | Survol, élément actif |
| `--line` | `#DCE3EF` | Bordures de carte |
| `--line2` | `#C3CDDF` | Bordures fortes, rail |
| `--ov` | `rgba(11,16,32,.36)` | Voile |
| `--tx` | `#0B1020` | Titres, valeurs |
| `--tx1` | `#1A2338` | Libellés forts |
| `--tx2` | `#3E4A66` | Texte courant |
| `--mut` | `#56627E` | Légendes, axes |
| `--off` | `#AAB4C8` | Désactivé |
| `--bt` | `#0052CC` | Liens, valeur transmise |
| `--tipbg` / `--tiptx` | `#0B1020` / `#F2F5FF` | Infobulle inversée |
| `--blue` | `#0068FF` | Aplats : boutons, switch |
| `--blueh` | `#2A7BFF` | Survol primaire |
| `--ok` | `#2F7BF0` | Barre transmise |
| `--blk` | `#E23A4E` | Barre bloquée |
| `--blkt` | `#C42235` | Texte bloqué |
| `--warn` | `#F59E0B` | Alerte |
| `--mint` | `#0E7C57` | OK |
| `--ign` | `#9AA5BD` | Barre ignorée |

### Jetons complémentaires

Repris de la maquette, dans les deux thèmes.

| Jeton | Sombre | Clair | Usage |
| --- | --- | --- | --- |
| `--hollow` | `#0A0E18` | `#F4F6FB` | Creux : graphe, sélecteurs segmentés |
| `--knob` | `#A9B4CF` | `#FFFFFF` | Bouton d'un interrupteur éteint |
| `--btint` | `rgba(0,104,255,.14)` | `rgba(0,104,255,.10)` | Fond d'élément actif, bandeau d'information |
| `--blktint` | `rgba(255,77,94,.12)` | `rgba(226,58,78,.10)` | Fond de bandeau d'erreur |
| `--warnt` | `#FFB36B` | `#B45309` | Texte d'alerte |
| `--warntint` | `rgba(255,154,61,.12)` | `rgba(245,158,11,.14)` | Fond de bandeau d'alerte |
| `--tipmut` | `#46506A` | `#A9B4CF` | Texte secondaire d'infobulle |
| `--sh` | `0 40px 120px -20px rgba(0,0,0,.9)` | `0 30px 80px -24px rgba(11,16,32,.35)` | Ombre des éléments flottants de la maquette |

## États visuels

### Les trois états d'un clic

| État | Jeton | Rendu | Sens |
| --- | --- | --- | --- |
| Transmis | `--ok` | Barre haute, pleine | Le jeu a reçu l'appui. |
| Retiré | `--blk` + hachures | Barre courte, hachurée | Appui supprimé : au-dessus de la limite, ou trop proche du précédent. Jamais retardé. |
| Ignoré | `--ign` | Barre grise | Clic d'un logiciel. Ni compté ni filtré. |

La hauteur et les hachures doublent la couleur : l'état reste lisible pour un daltonien et en niveaux de gris.

### Ligne de statut

| Texte | Point | Quand |
| --- | --- | --- |
| Actif sur Minecraft 1.8.9, Actif partout | Bleu | La souris est filtrée. |
| En attente de Minecraft | Gris | Le jeu n'est pas au premier plan. |
| Écoute de la souris rétablie | Orange | Le système l'avait coupée. |
| Autorisation requise | Orange | Linux ou macOS attend l'accord du joueur. |
| Souris non filtrée | Rouge | L'écoute n'a pas pu démarrer. |
| Désactivé | Gris atténué | Le limiteur est coupé. |

### Icône de la zone de notification

| État | Icône |
| --- | --- |
| Actif | Hexagone bleu |
| Limitation en cours | Hexagone bleu, pastille rouge |
| En veille | Hexagone bleu à 45 % d'opacité |
| Désactivé | Hexagone gris |

## Typographie

| Rôle | Police | Usage |
| --- | --- | --- |
| Chiffre CPS | Unbounded 800 · 76 / 1 | Une seule par écran : la valeur lue en jeu. |
| Valeur de réglage | JetBrains Mono 700 · 17 | Limite ou écart choisi. |
| Libellé fort | Inter 600 · 13.5 | Bandeaux, boutons, options. |
| Texte courant | Inter 400 · 13 à 13.5 | Statut, libellés. |
| Aide, légende | Inter 400 · 12 à 12.5 | Phrase sous un réglage, légende du graphe. |

Chiffres en `font-variant-numeric: tabular-nums` partout où ils changent en direct. Les polices sont embarquées dans l'application (pas de chargement réseau).

## Espacements

| Valeur | Usage |
| --- | --- |
| 4 px | Icône et texte serrés |
| 8 px | Puces, légendes |
| 12 px | Lignes de liste, écart entre cartes |
| 16 px | Groupes dans une carte |
| 20 px | Marge de page |

## Rayons

| Valeur | Usage |
| --- | --- |
| 10 px | Boutons, champs |
| 13 px | Bandeaux |
| 18 px | Cartes |
| 999 px | Switch, curseur |

## Élévation et mouvement

- Cartes à plat : bordure 1 px `--line`, pas d'ombre.
- Survol sobre : changement de fond vers `--raise` en 120 ms. Pas de halo, pas de soulèvement, pas de zoom.
- Temps réel : graphe à 30 Hz, compteurs à 10 Hz, sans interpolation.
- Si le système demande moins d'animations : aucun glissement, aucun fondu.

## Fenêtre

| Élément | Valeur |
| --- | --- |
| Taille par défaut | 440 × 620 |
| Taille minimale | 400 × 560 |
| Barre de titre (sans décoration du système) | 40 px |
| Marge de page | 20 px |

## Composants

| Composant | Variantes et états |
| --- | --- |
| Barre de titre | Logo, nom, paramètres, réduire, fermer |
| Ligne de statut | Point de couleur, phrase, switch |
| Compteur | CPS transmis en grand ; cliqués et retirés dessous |
| Graphe | 64 px de haut, une barre par clic sur 4 s ; gel et raison au survol ; zone d'essai |
| Contrôle segmenté | 2 à 4 options, une active en Wildya Blue |
| Curseur | Limite (10–20, repère à 18) ou écart (0–20 ms) |
| Switch | Activé, désactivé, focus |
| Bouton | Primaire, secondaire ; repos, survol, focus, désactivé |
| Bandeau | Information, alerte, erreur ; un titre, une phrase, un ou deux boutons |

## Accessibilité

Contrastes mesurés (WCAG 2.1) :

| Paire | Ratio | Niveau |
| --- | --- | --- |
| `#F2F5FF` sur `#0C111D` (texte, sombre) | 17,3:1 | AAA |
| `#A9B4CF` sur `#0C111D` (texte courant, sombre) | 9,1:1 | AAA |
| `#7C88A6` sur `#0C111D` (légende, sombre) | 5,3:1 | AA |
| `#3D8BFF` sur `#0C111D` (transmis, sombre) | 5,7:1 | AA |
| `#FF8A96` sur `#0C111D` (bloqué, sombre) | 8,4:1 | AAA |
| `#FFB36B` sur `#0C111D` (alerte, sombre) | 10,7:1 | AAA |
| `#FFFFFF` sur `#0068FF` (bouton primaire) | 4,75:1 | AA |
| `#0B1020` sur `#FFFFFF` (texte, clair) | 18,9:1 | AAA |
| `#3E4A66` sur `#FFFFFF` (texte courant, clair) | 8,8:1 | AAA |
| `#56627E` sur `#FFFFFF` (légende, clair) | 6,1:1 | AA |
| `#0052CC` sur `#FFFFFF` (transmis, clair) | 6,8:1 | AA |
| `#C42235` sur `#FFFFFF` (bloqué, clair) | 5,8:1 | AA |

Règles :

- Toute l'interface se pilote au clavier ; focus visible (anneau 2 px, décalage 2 px).
- Aucun état n'est porté par la couleur seule : texte, hachures ou icône l'accompagnent.
- Les éléments interactifs ont un nom accessible (curseurs, boutons d'icône, switchs).
- Le graphe expose un résumé textuel (clics transmis, retirés) aux lecteurs d'écran.
- Mouvement réduit respecté.

## Ton

Tutoiement, phrases courtes, verbes concrets. On dit ce qui se passe et ce que le joueur peut faire.

| Oui | Non |
| --- | --- |
| « Retire seulement les clics au-dessus de la limite. L'épée ne s'arrête jamais. » | « Seuil CPS : lissage actif. » |
| « Plus de 20 CPS transmis : le serveur peut te sanctionner. » | « Attention ! Mode dangereux ! » |
| « Ta souris n'est plus filtrée » | « Erreur : SetWindowsHookEx a échoué. » |

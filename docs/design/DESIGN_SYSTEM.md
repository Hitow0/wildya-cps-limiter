# Design system

Dérivé de la charte de la refonte du site Wildya. La référence visuelle est la maquette validée (planches « Charte » et « Composants ») ; ce document en est la version texte pour le développement. Les noms de jetons sont ceux des variables CSS de l'application.

## Ce qui vient du site, ce qui change

Repris du site :

- Fonds Abyss et textes au même hex que le site.
- Wildya Blue `#0068FF` réservé aux aplats ; texte blanc dessus à 4,75:1.
- Liens et valeurs bleues en `#3D8BFF`, survol `#85B6FC`.
- Unbounded 700–800 jamais sous 18 px ; Inter pour l'interface ; JetBrains Mono pour les données.
- Mint pour ce qui va bien, rouge pour ce qui bloque, orange pour ce qui alerte.
- Infobulle claire sur fond sombre, rayon 8 px.

Adapté à une application de bureau :

- Texte courant à 13–14 px : la fenêtre fait 1240 × 800 et tout doit tenir sans défilement.
- Unbounded sert aussi au gros chiffre CPS (64 px), seule valeur lue en jeu du coin de l'œil.
- Trois couleurs sémantiques figées pour les clics (transmis, bloqué, ignoré) ; rien d'autre ne les utilise.
- Les couleurs Gold et Discord du site ne sont pas utilisées.
- Cartes à plat, bordure 1 px, aucune ombre sauf modale et menus ; pas de halo ni de soulèvement au survol.
- Thème clair complet, même structure, contrastes recalculés.

## Couleurs

### Thème sombre (par défaut)

| Jeton | Valeur | Usage |
| --- | --- | --- |
| `--bg` | `#070A12` | Fond de fenêtre |
| `--deep` | `#05070D` | Barre de titre |
| `--side` | `#0A0E18` | Barre latérale, creux |
| `--card` | `#0C111D` | Cartes, modale |
| `--raise` | `#121A2B` | Survol, élément actif |
| `--line` | `#1A2438` | Bordures de carte |
| `--line2` | `#26314D` | Bordures fortes, rail |
| `--ov` | `rgba(3,5,10,.66)` | Voile de modale |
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
| `--warn` | `#FF9A3D` | No Debounce, alerte |
| `--mint` | `#2EE6A6` | OK, fluidité, détecté |
| `--ign` | `#56627E` | Barre ignorée |

### Thème clair

| Jeton | Valeur | Usage |
| --- | --- | --- |
| `--bg` | `#F4F6FB` | Fond de fenêtre |
| `--deep` | `#E6EBF3` | Barre de titre |
| `--side` | `#ECF0F7` | Barre latérale |
| `--card` | `#FFFFFF` | Cartes, modale |
| `--raise` | `#E9EEF6` | Survol, élément actif |
| `--line` | `#DCE3EF` | Bordures de carte |
| `--line2` | `#C3CDDF` | Bordures fortes, rail |
| `--ov` | `rgba(11,16,32,.36)` | Voile de modale |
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
| `--warn` | `#F59E0B` | No Debounce, alerte |
| `--mint` | `#0E7C57` | OK, fluidité, détecté |
| `--ign` | `#9AA5BD` | Barre ignorée |

### Jetons complémentaires

Repris de la maquette, dans les deux thèmes.

| Jeton | Sombre | Clair | Usage |
| --- | --- | --- | --- |
| `--hollow` | `#0A0E18` | `#F4F6FB` | Creux : timeline, sélecteurs segmentés, zone d'essai |
| `--knob` | `#A9B4CF` | `#FFFFFF` | Bouton d'un interrupteur éteint |
| `--btint` | `rgba(0,104,255,.14)` | `rgba(0,104,255,.10)` | Fond d'élément actif, pastille « Transmis » |
| `--blktint` | `rgba(255,77,94,.12)` | `rgba(226,58,78,.10)` | Fond de pastille « Bloqué » |
| `--warnt` | `#FFB36B` | `#B45309` | Texte d'alerte (No Debounce, en veille) |
| `--warntint` | `rgba(255,154,61,.12)` | `rgba(245,158,11,.14)` | Fond de pastille d'alerte |
| `--tipmut` | `#46506A` | `#A9B4CF` | Texte secondaire d'infobulle |
| `--sh` | `0 40px 120px -20px rgba(0,0,0,.9)` | `0 30px 80px -24px rgba(11,16,32,.35)` | Ombre de la modale et des notifications |

## États visuels

### Les trois états d'un clic

| État | Jeton | Rendu | Sens |
| --- | --- | --- | --- |
| Transmis | `--ok` | Barre pleine | L'appui est passé jusqu'au jeu. |
| Bloqué | `--blk` + hachures | Barre hachurée | Appui supprimé : limite atteinte, lissage ou rebond (debounce). Jamais retardé. |
| Ignoré | `--ign` | Barre plus courte, atténuée | Clic injecté par un logiciel, ou hors périmètre. Ni compté ni filtré. |

Les hachures doublent la couleur : l'état reste lisible pour un daltonien et en niveaux de gris.

### Pastilles de statut

| Texte | Couleur | Quand |
| --- | --- | --- |
| Limitation en cours | Rouge | Des appuis sont bloqués dans la dernière seconde. |
| Sous la limite | Mint | Smart actif, rien à bloquer. |
| Au-dessus de 20 CPS | Rouge | No Debounce et plus de 20 CPS transmis. |
| Aucun filtrage | Orange | No Debounce actif. |
| En attente de clics | Bleu | Actif, aucun appui récent. |
| En veille | Neutre | Minecraft n'est pas au premier plan. |
| Désactivé | Neutre atténué | Le limiteur est coupé. |

### Icône de la zone de notification

| État | Icône |
| --- | --- |
| Actif | Hexagone bleu |
| Limitation en cours | Hexagone bleu, pastille rouge |
| No Debounce | Hexagone orange |
| En veille | Hexagone bleu à 45 % d'opacité |
| Désactivé | Hexagone gris |

## Typographie

| Rôle | Police | Usage |
| --- | --- | --- |
| Chiffre CPS | Unbounded 800 · 64 / 1 | Une seule par écran : la valeur lue en jeu. |
| Titre de page | Unbounded 700 · 24 / 1.15 | En haut de chaque page. |
| Valeur de carte | Unbounded 700 · 40 / 1 | Limite choisie, gros compteurs. |
| Étiquette de section | JetBrains Mono 500 · 11 · +14 % | En tête de carte, en capitales. |
| Libellé fort | Inter 600 · 14 / 1.3 | Options, lignes de liste, boutons. |
| Texte courant | Inter 400 · 13.5 / 1.5 | Descriptions, aides. |
| Donnée | JetBrains Mono 700 · 13 / 1 | Heures, écarts, totaux de session. |
| Légende | Inter 500 · 12 / 1.35 | Axes, notes, sous-titres. |

Chiffres en `font-variant-numeric: tabular-nums` partout où ils changent en direct. Les polices sont embarquées dans l'application (pas de chargement réseau).

## Espacements

| Valeur | Usage |
| --- | --- |
| 4 px | Icône et texte serrés |
| 8 px | Puces, légendes |
| 12 px | Lignes de liste, écart entre cartes |
| 16 px | Groupes dans une carte |
| 20 px | Marge interne de carte |
| 24 px | Modale |
| 26 px | Marge de page |

## Rayons

| Valeur | Usage |
| --- | --- |
| 6 px | Chips, cases |
| 8 px | Infobulle, navigation |
| 10 px | Boutons, champs |
| 13 px | Options radio |
| 18 px | Cartes, modale |
| 999 px | Pastilles, switch |

## Élévation et mouvement

- Cartes à plat : bordure 1 px `--line`, pas d'ombre. L'ombre est réservée à la modale et aux menus.
- Survol sobre : changement de fond vers `--raise` en 120 ms. Pas de halo, pas de soulèvement, pas de zoom.
- Toasts : entrée 180 ms avec glissement de 8 px, sortie en fondu, durée 4 s.
- Temps réel : timeline et compteurs rafraîchis à 30 Hz, sans interpolation.
- Si Windows demande moins d'animations : aucun glissement, aucun fondu.

## Fenêtre

| Élément | Valeur |
| --- | --- |
| Taille par défaut | 1240 × 800 |
| Taille minimale | 1100 × 720 |
| Barre de titre (sans décoration Windows) | 38 px |
| Barre latérale | 220 px |
| Marge de page | 20 × 26 px |

## Composants

| Composant | Variantes et états |
| --- | --- |
| Bouton | Primaire, secondaire, fantôme, danger ; repos, survol, focus, désactivé ; hauteurs 32, 36, 44 px |
| Switch | Activé, désactivé, focus |
| Contrôle segmenté | 2 à 4 options, une active en Wildya Blue |
| Curseur | Limite CPS (1–20, repère à 18), debounce (0–10 ms) ; désactivé en No Debounce |
| Carte d'option | Radio avec titre, étiquette et description ; variante d'avertissement orange pour No Debounce |
| Champ | Repos, focus (anneau `#3D8BFF` 2 px), erreur |
| Timeline | Barres par état, infobulle claire au survol, gel de l'affichage pendant le survol |
| Histogramme | Barres empilées transmis et bloqués sur 30 s, ligne de limite et ligne serveur |
| Tuile KPI | Libellé, valeur en JetBrains Mono, couleur d'état |
| Bandeau système | Hook perdu, Minecraft en administrateur, clics injectés, mise à jour prête |
| Toast | Titre, phrase, couleur d'accent |
| Modale | Paramètres à onglets |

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
- Les éléments interactifs ont un nom accessible (`aria-label` des curseurs, des boutons d'icône, des switchs).
- La timeline expose un résumé textuel (nombre d'appuis, transmis, bloqués) aux lecteurs d'écran.
- Mouvement réduit respecté.

## Ton

Tutoiement, phrases courtes, verbes concrets. On dit ce qui se passe et ce que le joueur peut faire.

| Oui | Non |
| --- | --- |
| « Limite atteinte : 18 clics déjà transmis dans la dernière seconde. Bloqué, pas retardé. » | « Erreur : seuil CPS dépassé. » |
| « Tu n'es plus protégé : au-delà de 20 CPS, le serveur peut te kick ou te bannir. » | « Attention ! Mode dangereux ! » |
| « Hook retiré : ta souris est rendue à Windows. » | « Le service a été arrêté avec succès. » |

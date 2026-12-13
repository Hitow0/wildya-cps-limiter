# Dépannage

> Les cas marqués « vu en test » viennent des tests en jeu du build final ([WCL-035](../development/TESTING.md#tests-en-jeu-du-build-final-wcl-035)) et du test des mises à jour ([WCL-040](../development/TESTING.md#mise-à-jour-signée-wcl-040)). Les autres décrivent le comportement prévu par la conception. Les messages cités sont ceux de l'application.

## Le limiteur ne bloque rien en jeu

| Cause | Signe | Solution |
| --- | --- | --- |
| Minecraft lancé en administrateur (vu en test) | Bandeau « Minecraft tourne en administrateur » ; le compteur du jeu dépasse ta limite | « Relancer en administrateur » dans le bandeau, puis accepte la demande de Windows : le limiteur reprend tes réglages en cours. Ou relance Minecraft sans les droits administrateur. |
| Minecraft 1.13 ou plus récent (vu en test sur 26.2) | « Minecraft … n'est pas prise en charge · rien n'est filtré » | Aucune : ces versions lisent la souris sans passer par Windows, le limiteur ne peut pas les filtrer. La V1 prend en charge la 1.8.9 et la 1.7.10. |
| Client non reconnu | « En veille » et « Minecraft non détecté » alors que le jeu est au premier plan | Passe le périmètre en « Global » (page Limiteur), puis signale le client. Le limiteur reconnaît la fenêtre LWJGL 2 de la 1.8.9 et de la 1.7.10. |
| Limiteur désactivé ou en No Debounce | Pastille « Désactivé » ou « Sans filtrage » | Réactive-le, ou repasse en Smart CPS Limiter. |
| Écoute de la souris coupée par Windows | Bandeau « Écoute souris rétablie », ou « Filtrage arrêté » si la relance a échoué | Le premier se règle seul. Pour le second, « Relancer le filtrage ». Si ça revient souvent, signale-le avec la configuration du PC. |

## Ma limite revient à 18 à chaque lancement (vu en test)

C'est voulu : à chaque lancement, le mode, la limite et le périmètre reprennent les valeurs par défaut de Paramètres, Comportement (« Mode par défaut », « Limite CPS par défaut », « Périmètre d'application »). Règle-les là pour garder ta limite d'une partie à l'autre. Le lissage, le debounce et les boutons limités, eux, restent comme tu les as laissés.

La relance en administrateur et « Redémarrer maintenant » d'une mise à jour gardent les réglages en cours.

## Mon épée s'arrête par moments (vu en test)

Avec une limite basse et sans lissage, tes premiers clics de la seconde passent tous, puis plus rien jusqu'à ce que la fenêtre glisse : l'épée s'arrête un instant. Le lissage (Standard ou Fort, page Limiteur) répartit les clics transmis sur la seconde et réduit ces trous. Une limite plus proche de 18 les réduit aussi.

## Le debounce ne change rien, ou coupe des clics (vu en test)

À 10 ms, le test n'a montré aucune différence sentie avec 0 ms, mais 3 % des appuis butterfly ont été coupés : deux doigts peuvent reposer le bouton moins de 10 ms après un relâchement. Garde 0 ms tant que ta souris ne double-clique pas toute seule.

Si elle double-clique toute seule, monte le debounce par pas de 1 ms et regarde le compteur de rebonds. Un switch usé qui rebondit longtemps se remplace : le debounce ne le répare pas.

## Un appui long (minage, arc) se coupe

Probablement un rebond à l'appui avec un debounce actif : le relâchement intermédiaire est transmis et le jeu voit le bouton relâché. Baisse le debounce ou remets-le à 0.

## Des clics apparaissent en gris (« ignorés »)

Un logiciel envoie des clics injectés : macro, logiciel de souris avec clic automatique, bureau à distance, outil d'accessibilité. Ils ne sont ni comptés ni filtrés, par principe ; le serveur, lui, les voit. Le bandeau « Un autre outil injecte des clics » le signale : coupe la fonction en cause si tu ne l'utilises pas volontairement.

## Un bouton semble resté enfoncé

Ce cas ne doit jamais se produire : les relâchements ne sont jamais bloqués (vérifié en jeu, 808 appuis gauche et droit). Clique une fois pour relâcher, quitte le limiteur depuis la zone de notification (le hook est retiré), puis signale le problème avec l'heure et les réglages utilisés.

## La mise à jour ne se fait pas

| Message ou signe | Cause | Solution |
| --- | --- | --- |
| Rien ne se passe | Vérification coupée, ou pas encore faite | Paramètres, Général, « Rechercher les mises à jour », ou « Vérifier les mises à jour » dans À propos. La vérification automatique passe 30 s après le lancement, puis toutes les 6 h. |
| « Vérification impossible : … » | Pas de connexion, GitHub injoignable, ou préversion : tant que le dépôt est privé, le fichier des versions n'est pas lisible (vu en test) | Réessaie plus tard ; la vérification automatique réessaie seule. Pour une préversion, c'est normal jusqu'à la v1.0.0 publique. |
| « Téléchargement refusé : … » (vu en test) | Le fichier téléchargé ne correspond pas à la signature attendue | Ne l'installe pas à la main : réessaie plus tard, et signale-le s'il persiste. C'est la protection contre un fichier modifié. |
| « Version … disponible » au lieu de « Mise à jour … prête » | Copie portable : elle n'est pas remplacée en place | « Notes de version » ouvre la page de la version : télécharge l'archive et remplace l'ancien fichier. |
| « Installation impossible : … » | L'installeur n'a pas pu démarrer | Quitte le limiteur : la mise à jour prête s'installe à la fermeture. Sinon, installe la nouvelle version depuis sa page. |

## L'antivirus ou SmartScreen bloque l'application

Vérifie d'abord que le fichier est authentique : somme SHA-256 identique à celle de `SHA256SUMS.txt` et, pour une version stable, signature au nom de Wildya Network ([INSTALLATION.md](../user/INSTALLATION.md)). Une préversion non signée déclenche SmartScreen : ne passe outre qu'après cette vérification. Si tout correspond, c'est un faux positif dû au hook souris : signale-le à l'éditeur de l'antivirus et à l'équipe.

## L'application consomme trop

Fenêtre fermée, mesurée à 0,3 à 0,5 % d'un cœur et 5 Mo de mémoire de travail en jeu ([mesures](../development/TESTING.md#performance)). Fenêtre ouverte, l'affichage en direct coûte davantage : jusqu'à 41 % d'un cœur pendant une rafale de clics. En jeu, ferme la fenêtre : le limiteur continue dans la zone de notification. Si les chiffres sont nettement au-dessus fenêtre fermée, signale-le.

## Remettre l'application à zéro

1. Quitter depuis la zone de notification.
2. Supprimer le dossier `%APPDATA%\Wildya\CPS Limiter`.
3. Relancer : tous les réglages reviennent à leur valeur par défaut.

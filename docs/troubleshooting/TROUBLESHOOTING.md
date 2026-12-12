# Dépannage

> Comportements prévus par la conception. Cette page sera complétée avec les cas réels rencontrés pendant les tests et les bêtas.

## Le limiteur ne bloque rien en jeu

| Cause probable | Signe | Solution |
| --- | --- | --- |
| Minecraft lancé en administrateur | Bandeau « Minecraft tourne en administrateur » | Relancer le limiteur en administrateur depuis le bandeau, ou lancer Minecraft normalement. |
| Client non reconnu | État « En veille » alors que le jeu est au premier plan | Passer le périmètre en « Global », puis signaler le client pour qu'il soit ajouté à la liste. |
| Limiteur désactivé ou en No Debounce | Pastille « Désactivé » ou « Aucun filtrage » | Réactiver, repasser en Smart CPS Limiter. |
| Hook retiré par Windows | Bandeau « Écoute souris rétablie » | Rien à faire : le hook est réinstallé automatiquement. Si c'est fréquent, le signaler avec la configuration du PC. |

## Des clics apparaissent en gris (« ignorés »)

Un logiciel envoie des clics injectés : macro, logiciel de souris avec fonction de clic automatique, bureau à distance, outil d'accessibilité. Ils ne sont ni comptés ni filtrés, par principe. Le bandeau indique leur présence ; désactive la fonction en cause si tu ne l'utilises pas volontairement.

## Ma souris double-clique toute seule

Monte le debounce par pas de 1 ms (page Limiteur) et regarde le compteur de rebonds. Au-delà de quelques millisecondes, des appuis butterfly volontaires peuvent être coupés. Un switch usé qui rebondit longtemps se remplace : le debounce ne le répare pas.

## Un appui long (minage, arc) se coupe

Probablement un rebond à l'appui avec un debounce actif : le relâchement intermédiaire est transmis, le jeu voit le bouton relâché. Baisse le debounce ou remets-le à 0.

## Un bouton semble resté enfoncé

Ce cas ne doit jamais se produire : les relâchements ne sont jamais bloqués. Clique une fois pour relâcher, quitte l'application depuis la zone de notification (le hook est retiré), puis signale le problème avec l'heure et les réglages utilisés.

## L'antivirus ou SmartScreen bloque l'application

Vérifie d'abord que le fichier est authentique : signature au nom de Wildya Network et somme SHA-256 identique à celle de `SHA256SUMS.txt` (voir [SECURITY.md](../../SECURITY.md)). Si c'est le cas, c'est un faux positif dû au hook souris : signale-le à l'éditeur de l'antivirus et à l'équipe.

## L'application consomme trop

Fenêtre fermée, elle doit rester sous 1 % de processeur et 40 Mo de mémoire. La fenêtre ouverte coûte davantage (rendu à 30 images par seconde). Si les chiffres sont nettement au-dessus fenêtre fermée, signale-le.

## Remettre l'application à zéro

1. Quitter depuis la zone de notification.
2. Supprimer le dossier `%APPDATA%\Wildya\CPS Limiter`.
3. Relancer : tous les réglages reviennent à leur valeur par défaut.

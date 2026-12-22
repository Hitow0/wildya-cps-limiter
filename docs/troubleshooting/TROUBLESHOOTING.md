# Dépannage

> Les cas marqués « vu en test » viennent des [tests en jeu sous Windows](../development/TESTING.md#tests-en-jeu-du-build-final-wcl-035). Les autres décrivent le comportement prévu. Linux et macOS n'ont pas encore été testés en jeu.

## Rien n'est filtré en jeu

La première ligne de la fenêtre dit pourquoi.

| Ce que tu vois | Cause | Solution |
| --- | --- | --- |
| « Désactivé » | Limiteur coupé | Active l'interrupteur. |
| « Autorisation requise » | Linux ou macOS n'autorise pas encore le limiteur | « Autoriser » dans le bandeau ([Linux](#linux), [macOS](#macos)). |
| « Minecraft tourne en administrateur » (vu en test) | Windows cache les clics du jeu au limiteur | « Relancer en administrateur ». Ou relance Minecraft sans ces droits. |
| « Minecraft … n'est pas filtrée » (vu en test sur 26.2) | Sous Windows, la 1.13 et les versions suivantes lisent la souris par une voie que le limiteur ne peut pas couper | Aucune. La 1.8.9 et la 1.7.10 sont prises en charge. |
| « En attente de Minecraft » alors que tu es en jeu | Client non reconnu | Paramètres, Filtrer, « Partout », puis signale le nom du client. |
| « Souris non filtrée » | L'écoute de la souris n'a pas pu démarrer | « Réessayer ». Si ça revient, signale-le avec ton système. |
| « Actif », mais aucun clic retiré | Tu restes sous ta limite | C'est voulu : Smart CPS ne touche à rien sous la limite. |

## Je dépasse ma limite de 1 ou 2 CPS

C'est voulu. Au-dessus de la limite, Smart CPS laisse passer un clic quand le dernier date de 200 ms ou plus, pour que l'épée ne s'arrête pas. Le total ne dépasse jamais 20 par seconde. Si tu veux plus de marge, baisse la limite.

## Mon épée s'arrête par moments

- **Limite à 19 ou 20** : il reste trop peu de marge sous le serveur. Reviens à 18.
- **Mode Debounce** : un écart trop long retire de vrais clics. Baisse-le ou passe en Smart CPS.
- **Limite de 10 à 18 en Smart CPS** : ça ne doit pas arriver. Signale-le avec ta limite et ton nombre de CPS.

## Le debounce coupe de vrais clics

En butterfly, un doigt peut reposer le bouton quelques millisecondes après que l'autre l'a relâché. Sur un butterfly enregistré à 18 CPS, 10 ms retirent 3,5 % des clics et 20 ms en retirent 20 %. Baisse l'écart. À 0 ms, rien n'est retiré.

Un debounce ne remplace pas une souris usée : un switch qui rebondit longtemps se change.

## Un appui long (minage, arc) se coupe

Probablement un rebond en mode Debounce : le jeu voit le bouton relâché. Baisse l'écart, ou passe en Smart CPS.

## Des clics apparaissent en gris

Un logiciel envoie des clics : macro, logiciel de souris, bureau à distance, outil d'accessibilité. Ils ne sont ni comptés ni filtrés ; le serveur, lui, les voit. Coupe la fonction en cause si tu ne l'utilises pas volontairement. Sous Linux, ces clics n'apparaissent pas du tout.

## Un bouton semble resté enfoncé

Ce cas ne doit jamais se produire : les relâchements ne sont jamais bloqués. Clique une fois pour relâcher, quitte le limiteur depuis la zone de notification, puis signale le problème avec ton système et tes réglages.

## Linux

| Problème | Solution |
| --- | --- |
| « Autoriser » échoue ou rien ne change | Débranche et rebranche ta souris, ou redémarre. Sans `pkexec`, installe la règle à la main ([INSTALLATION.md](../user/INSTALLATION.md#linux)). |
| « Souris non filtrée » en jeu | Un autre logiciel a déjà pris la souris (remappeur de boutons, par exemple). Ferme-le. |
| Sensibilité ou accélération différente en jeu | La souris filtrée porte le même nom que la vraie, mais certains bureaux règlent chaque souris à part. Désactive l'accélération pour toutes les souris et signale-le. |
| Minecraft jamais détecté | Il tourne sans X11 ni XWayland. Paramètres, Filtrer, « Partout ». |
| Pas d'icône | GNOME demande l'extension AppIndicator. |

## macOS

| Problème | Solution |
| --- | --- |
| « L'application ne peut pas être ouverte » | Réglages Système, Confidentialité et sécurité, « Ouvrir quand même » ([INSTALLATION.md](../user/INSTALLATION.md#macos)). |
| Autorisation donnée, mais « Autorisation requise » reste | Retire l'application de la liste Accessibilité avec « − », puis autorise-la à nouveau. Une mise à jour peut le demander. |
| La version de Minecraft n'est pas affichée | Normal : la lire demanderait le droit d'enregistrer ton écran. |

## La mise à jour ne se fait pas

| Message ou signe | Cause | Solution |
| --- | --- | --- |
| Rien ne se passe | Vérification coupée, ou pas encore faite | Paramètres, « Vérifier les mises à jour ». La vérification automatique passe 30 s après le lancement, puis toutes les 6 h. |
| « Vérification impossible : … » (vu en test) | Pas de connexion, GitHub injoignable, ou aucune version stable publiée | Réessaie plus tard. |
| « Téléchargement refusé : … » (vu en test) | Le fichier ne correspond pas à la signature attendue | Ne l'installe pas à la main : réessaie plus tard, et signale-le s'il persiste. |
| « Voir la version » au lieu de « Redémarrer » | Archive portable ou paquet `.deb` : pas de remplacement automatique | Télécharge la nouvelle version depuis sa page. |

## L'antivirus ou SmartScreen bloque l'application

Vérifie d'abord la somme SHA-256 ([INSTALLATION.md](../user/INSTALLATION.md#vérifier-le-téléchargement)). Le limiteur n'a pas de signature Authenticode et déclenche SmartScreen : ne passe outre qu'après cette vérification. Si tout correspond, c'est un faux positif dû à l'écoute de la souris : signale-le à l'éditeur de l'antivirus et à l'équipe.

## L'application consomme trop

En jeu, ferme la fenêtre : le limiteur continue dans la zone de notification, sans affichage à dessiner. Mesuré sous Windows avant la refonte de l'interface : 0,3 à 0,5 % d'un cœur et 5 Mo fenêtre fermée ([mesures](../development/TESTING.md#performance)).

## Remettre l'application à zéro

1. Quitte depuis la zone de notification.
2. Supprime le dossier des réglages : `%APPDATA%\Wildya\CPS Limiter`, `~/.config/wildya-cps-limiter` ou `~/Library/Application Support/Wildya CPS Limiter`.
3. Relance.

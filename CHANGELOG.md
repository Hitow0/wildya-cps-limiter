# Changelog

Toutes les évolutions notables sont consignées ici. Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/). Versions : [Semantic Versioning](https://semver.org/lang/fr/).

## [Non publié]

### Modifié

- Le limiteur devient un logiciel libre sous GPL-3.0, dans un dépôt public : chacun peut lire ce qu'il fait. Les noms et logos Wildya restent réservés.
- À propos affiche la licence GPL-3.0.
- Pas de signature Authenticode, v1.0.0 comprise : SignPath Foundation, qui signe gratuitement des projets open source, a jugé le limiteur trop récent. Windows SmartScreen avertit au premier lancement ; la somme SHA-256 et la signature des mises à jour protègent le téléchargement.
- À propos affiche « Non signé », sans parler de préversion.

## [1.0.0-rc.1] - 2026-12-13

Préversion de test, non signée : Windows SmartScreen avertit au lancement de l'installeur. Vérifie d'abord la somme SHA-256 avec `SHA256SUMS.txt` (guide `docs/user/INSTALLATION.md` du dépôt). Testée en jeu sur Lunar Client 1.8.9 et Windows 11 ; Windows 10 et les autres clients restent à tester. Tant que le dépôt est privé, « Vérifier les mises à jour » répond « Vérification impossible » : la mise à jour automatique sert à partir de la v1.0.0 publique.

### Ajouté

- **Smart CPS Limiter** : limite de 1 à 20 CPS, 18 par défaut, sur une seconde glissante. Un appui est transmis tout de suite ou supprimé : jamais retardé, jamais rejoué, aucun clic ajouté.
- **Lissage** Désactivé, Standard ou Fort, pensé pour les 20 ticks par seconde du jeu. Il n'agit qu'à partir de N − 3 appuis transmis dans la seconde : mesuré en jeu, une version plus tôt retirait 10 % des clics d'un butterfly sous la limite (ADR-001, D3).
- **Debounce** de 0 à 10 ms, 0 par défaut, contre les rebonds du switch. **No Debounce** : aucun filtrage, statistiques toujours visibles.
- **Périmètre** : Minecraft 1.8.9 et 1.7.10 au premier plan, ou global. Clic gauche et clic droit limités séparément. Les versions 1.13 et plus sont reconnues et signalées : le limiteur ne fait pas semblant de les filtrer.
- **Écoute de la souris surveillée** : réinstallée seule si Windows la retire, signalée par un bandeau. Les relâchements ne sont jamais bloqués.
- **Interface** : tableau de bord (CPS en direct, état, mode, limite, session, timeline), page Clics (timeline détaillée, histogramme sur 30 s, journal avec la raison de chaque blocage), page Limiteur avec zone d'essai, paramètres, thèmes sombre, clair et système.
- **Zone de notification** : le limiteur continue fenêtre fermée ; infobulle avec l'état et les CPS ; menu pour ouvrir, activer, changer de mode et quitter.
- **Bandeaux et notifications** : filtrage arrêté, Minecraft lancé en administrateur (avec relance du limiteur en administrateur, qui garde les réglages en cours), écoute rétablie, clics injectés par un autre logiciel.
- **Lancement** au démarrage de Windows et minimisé, au choix ; mode, limite et périmètre par défaut appliqués à chaque lancement.
- **Mise à jour automatique signée** : vérification au lancement puis toutes les 6 h, désactivable ; téléchargement en arrière-plan, signature vérifiée avant installation ; installation à la fermeture du limiteur ou sur « Redémarrer maintenant », jamais pendant une partie. Boutons « Vérifier les mises à jour » et « Notes de version » dans À propos.
- **Installeur** par utilisateur, sans droits administrateur, et **archive portable**, pour Windows 10 et 11 x64. Sommes SHA-256 de chaque fichier publié, guide d'installation et de vérification.
- **Signature Authenticode** prête, active dès que le signataire est choisi : une version stable refuse de sortir sans elle.
- **Rien ne sort du PC** : pas de télémétrie, statistiques en mémoire seulement. Seule requête réseau : la lecture de la dernière version publiée.
- Développement : ADR-001, documentation produit, architecture, sécurité, tests, livraison et dépannage ; CI de la documentation, du code Rust et de l'interface, des dépendances, du build Windows et des releases ; tickets WCL-001 à WCL-044.

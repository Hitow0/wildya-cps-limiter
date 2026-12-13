# Changelog

Toutes les évolutions notables sont consignées ici. Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/). Versions : [Semantic Versioning](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté

- Mise à jour automatique signée (WCL-040) : vérification au lancement puis toutes les 6 h, désactivable ; téléchargement en arrière-plan, signature vérifiée avant installation ; installation à la fermeture du limiteur ou sur « Redémarrer maintenant », jamais pendant une partie. Boutons « Vérifier les mises à jour » et « Notes de version » dans À propos.
- Workflow de release (WCL-040) : brouillon de release à partir d'un tag, avec installeur, archive portable, sommes SHA-256 et manifeste de mise à jour vérifié.

- Dépôt initial : README, documentation produit, design et architecture, ADR-001 acceptée.
- Règles Git, modèles d'issues et de pull request, CODEOWNERS.
- CI initiale : vérification de la documentation (Markdown, liens) et recherche de secrets.
- Tickets WCL-001 à WCL-044 et feuille de route.
- Prototype du moteur d'entrée (WCL-021) : sonde `wcl-probe`, banc `wcl-bench`, CI du prototype, premiers résultats mesurés.

### Modifié

- Lissage : n'agit plus qu'à partir de N − 3 appuis transmis dans la seconde. Mesuré en jeu, il retirait 10 % des clics d'un butterfly sous la limite (ADR-001, D3).
